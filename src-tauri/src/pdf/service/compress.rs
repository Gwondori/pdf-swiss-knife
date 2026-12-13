// PDF compression: structural clean-up plus optional image downsampling.
use std::collections::HashSet;
use std::path::Path;

use image::imageops::FilterType;
use image::{DynamicImage, GrayImage, RgbImage};
use lopdf::{Document, Object, ObjectId, Stream};
use rayon::prelude::*;

use crate::core::error::AppResult;
use crate::core::fs_util::file_size;
use crate::core::image_codec::encode_jpeg;
use crate::pdf::config::{COMPRESS_HIGH, COMPRESS_LOW, COMPRESS_MEDIUM};
use crate::pdf::model::dto::{CompressLevel, CompressRequest, CompressResult};
use crate::pdf::service::document_io::{load, save_compact, strip_encryption};

const SUPPORTED_BITS_PER_COMPONENT: i64 = 8;

#[derive(Debug, Clone, Copy)]
struct ImagePreset {
    max_side: u32,
    quality: u8,
}

pub fn compress(request: &CompressRequest) -> AppResult<CompressResult> {
    let original_size = file_size(Path::new(&request.source.path))?;
    let mut document = load(&request.source)?;
    strip_encryption(&mut document);

    if let Some(preset) = preset_for(request.level) {
        let replaced = recompress_images(&mut document, preset);
        log::debug!("recompressed {replaced} images");
    }
    document.delete_zero_length_streams();
    document.prune_objects();
    document.renumber_objects();
    document.compress();

    let output_path = Path::new(&request.output_path);
    save_compact(&mut document, output_path)?;
    let compressed_size = file_size(output_path)?;
    log::info!("compressed {} from {original_size} to {compressed_size} bytes", request.source.path);
    Ok(CompressResult { output_path: request.output_path.clone(), original_size, compressed_size })
}

fn preset_for(level: CompressLevel) -> Option<ImagePreset> {
    let (max_side, quality) = match level {
        CompressLevel::Lossless => return None,
        CompressLevel::Low => COMPRESS_LOW,
        CompressLevel::Medium => COMPRESS_MEDIUM,
        CompressLevel::High => COMPRESS_HIGH,
    };
    Some(ImagePreset { max_side, quality })
}

// Re-encodes eligible images as JPEG and keeps the result only when it is smaller.
fn recompress_images(document: &mut Document, preset: ImagePreset) -> usize {
    let soft_masks = soft_mask_ids(document);
    let candidates: Vec<(ObjectId, Stream)> = document
        .objects
        .iter()
        .filter(|(id, _)| !soft_masks.contains(id))
        .filter_map(|(id, object)| object.as_stream().ok().map(|stream| (*id, stream.clone())))
        .filter(|(_, stream)| is_image(stream))
        .collect();

    let replacements: Vec<(ObjectId, Stream)> = candidates
        .into_par_iter()
        .filter_map(|(id, stream)| recompress_image(&stream, preset).map(|new_stream| (id, new_stream)))
        .collect();

    let count = replacements.len();
    for (id, stream) in replacements {
        document.objects.insert(id, Object::Stream(stream));
    }
    count
}

fn soft_mask_ids(document: &Document) -> HashSet<ObjectId> {
    document
        .objects
        .values()
        .filter_map(|object| object.as_stream().ok())
        .filter_map(|stream| stream.dict.get(b"SMask").and_then(Object::as_reference).ok())
        .collect()
}

fn is_image(stream: &Stream) -> bool {
    stream.dict.get(b"Subtype").and_then(Object::as_name).map(|name| name == b"Image").unwrap_or(false)
}

fn recompress_image(stream: &Stream, preset: ImagePreset) -> Option<Stream> {
    let decoded = decode_image(stream)?;
    let resized = fit_within(decoded, preset.max_side);
    let encoded = encode_jpeg(&resized, preset.quality).ok()?;
    if encoded.len() >= stream.content.len() {
        return None;
    }
    let mut dict = stream.dict.clone();
    dict.set("Width", resized.width() as i64);
    dict.set("Height", resized.height() as i64);
    dict.set("Filter", "DCTDecode");
    dict.remove(b"DecodeParms");
    Some(Stream::new(dict, encoded).with_compression(false))
}

// Decodes 8-bit DeviceRGB/DeviceGray images stored raw, as Flate or as JPEG.
// Anything else (masks, indexed colour, CMYK, JBIG2 ...) is left untouched.
fn decode_image(stream: &Stream) -> Option<DynamicImage> {
    let dict = &stream.dict;
    if dict.has(b"ImageMask") || dict.has(b"Decode") || dict.has(b"Mask") {
        return None;
    }
    if dict.get(b"BitsPerComponent").and_then(Object::as_i64).ok()? != SUPPORTED_BITS_PER_COMPONENT {
        return None;
    }
    let is_gray = match dict.get(b"ColorSpace").and_then(Object::as_name).ok()? {
        b"DeviceRGB" => false,
        b"DeviceGray" => true,
        _ => return None,
    };
    let width = dict.get(b"Width").and_then(Object::as_i64).ok()? as u32;
    let height = dict.get(b"Height").and_then(Object::as_i64).ok()? as u32;

    let filters = stream.filters().ok().unwrap_or_default();
    let image = match filters.as_slice() {
        [filter] if *filter == b"DCTDecode" => {
            image::load_from_memory_with_format(&stream.content, image::ImageFormat::Jpeg).ok()?
        }
        [] | [_] => {
            if filters.first().is_some_and(|filter| *filter != b"FlateDecode") || dict.has(b"DecodeParms") {
                return None;
            }
            let samples = if filters.is_empty() { stream.content.clone() } else { stream.decompressed_content().ok()? };
            if is_gray {
                DynamicImage::ImageLuma8(GrayImage::from_raw(width, height, samples)?)
            } else {
                DynamicImage::ImageRgb8(RgbImage::from_raw(width, height, samples)?)
            }
        }
        _ => return None,
    };
    // A JPEG whose colour model does not match the declared colour space is skipped.
    if image.color().has_color() == is_gray {
        return None;
    }
    Some(image)
}

fn fit_within(image: DynamicImage, max_side: u32) -> DynamicImage {
    if image.width().max(image.height()) <= max_side {
        return image;
    }
    image.resize(max_side, max_side, FilterType::Triangle)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pdf::model::dto::{ImageSource, PageSizeMode, PdfSource};
    use crate::pdf::service::image_to_pdf::build_document;
    use image::Rgb;
    use lopdf::dictionary;

    // A noisy photo-like PNG compresses badly with Flate, so JPEG recompression has something to win.
    fn write_noise_png(path: &Path, side: u32) {
        let image = RgbImage::from_fn(side, side, |x, y| {
            let seed = x.wrapping_mul(2_654_435_761).wrapping_add(y.wrapping_mul(40_503));
            Rgb([(seed >> 3) as u8, (seed >> 11) as u8, (seed >> 19) as u8])
        });
        image.save(path).unwrap();
    }

    fn compress_with(level: CompressLevel) -> CompressResult {
        let dir = tempfile::tempdir().unwrap();
        let (png, input, output) = (dir.path().join("n.png"), dir.path().join("in.pdf"), dir.path().join("out.pdf"));
        write_noise_png(&png, 1200);
        let images = [ImageSource { path: png.to_string_lossy().into_owned(), rotation: 0 }];
        build_document(&images, &PageSizeMode::Original).unwrap().save(&input).unwrap();
        let result = compress(&CompressRequest {
            source: PdfSource { path: input.to_string_lossy().into_owned(), password: None },
            level,
            output_path: output.to_string_lossy().into_owned(),
        })
        .unwrap();
        assert_eq!(Document::load(&output).unwrap().get_pages().len(), 1);
        result
    }

    #[test]
    fn lossy_levels_shrink_photos() {
        let lossless = compress_with(CompressLevel::Lossless);
        let high = compress_with(CompressLevel::High);
        assert!(high.compressed_size < lossless.compressed_size);
        assert!(high.compressed_size < high.original_size);
    }

    #[test]
    fn fit_within_keeps_aspect_ratio() {
        let image = DynamicImage::ImageRgb8(RgbImage::new(400, 200));
        let fitted = fit_within(image, 100);
        assert_eq!((fitted.width(), fitted.height()), (100, 50));
    }

    #[test]
    fn skips_unsupported_colour_spaces() {
        let stream = Stream::new(
            dictionary! {
                "Subtype" => "Image", "Width" => 1, "Height" => 1,
                "ColorSpace" => "DeviceCMYK", "BitsPerComponent" => 8,
            },
            vec![0, 0, 0, 0],
        );
        assert!(decode_image(&stream).is_none());
    }
}
