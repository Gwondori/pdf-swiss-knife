// Embeds raster images as PDF image XObjects. JPEG data is passed through untouched when its
// colour model maps directly to a PDF colour space. Anything else is decoded and Flate packed,
// with its alpha channel as a soft mask.
use std::io::Cursor;
use std::path::Path;

use image::{DynamicImage, ImageFormat as RasterFormat, ImageReader};
use lopdf::{dictionary, Document, ObjectId, Stream};

use crate::core::error::AppResult;

// JPEG markers used to read the component count from the frame header.
const JPEG_MARKER_PREFIX: u8 = 0xFF;
const JPEG_SOF_MARKERS: [u8; 13] = [0xC0, 0xC1, 0xC2, 0xC3, 0xC5, 0xC6, 0xC7, 0xC9, 0xCA, 0xCB, 0xCD, 0xCE, 0xCF];
const JPEG_STANDALONE_MARKERS: std::ops::RangeInclusive<u8> = 0xD0..=0xD9;
const JPEG_SOF_COMPONENTS_OFFSET: usize = 7;
const GRAY_COMPONENTS: u8 = 1;
const RGB_COMPONENTS: u8 = 3;

pub struct EmbeddedImage {
    pub id: ObjectId,
    pub width: u32,
    pub height: u32,
}

pub fn embed_image_file(document: &mut Document, path: &Path) -> AppResult<EmbeddedImage> {
    embed_image_bytes(document, std::fs::read(path)?)
}

// Embeds an image held in memory, in any format the `image` crate can read.
pub fn embed_image_bytes(document: &mut Document, bytes: Vec<u8>) -> AppResult<EmbeddedImage> {
    let format = image::guess_format(&bytes)?;
    if format == RasterFormat::Jpeg {
        if let Some(embedded) = embed_jpeg_passthrough(document, &bytes)? {
            return Ok(embedded);
        }
    }
    let decoded = ImageReader::with_format(Cursor::new(bytes), format).decode()?;
    Ok(embed_decoded(document, decoded))
}

// Embeds JPEG bytes as-is (DCTDecode) when the colour model maps directly to a PDF colour space.
fn embed_jpeg_passthrough(document: &mut Document, bytes: &[u8]) -> AppResult<Option<EmbeddedImage>> {
    let color_space = match jpeg_component_count(bytes) {
        Some(GRAY_COMPONENTS) => "DeviceGray",
        Some(RGB_COMPONENTS) => "DeviceRGB",
        _ => return Ok(None),
    };
    let (width, height) = ImageReader::with_format(Cursor::new(bytes), RasterFormat::Jpeg).into_dimensions()?;
    let dict = dictionary! {
        "Type" => "XObject",
        "Subtype" => "Image",
        "Width" => width as i64,
        "Height" => height as i64,
        "ColorSpace" => color_space,
        "BitsPerComponent" => 8,
        "Filter" => "DCTDecode",
    };
    let id = document.add_object(Stream::new(dict, bytes.to_vec()).with_compression(false));
    Ok(Some(EmbeddedImage { id, width, height }))
}

// Reads the number of colour components from the first SOF segment.
fn jpeg_component_count(bytes: &[u8]) -> Option<u8> {
    let mut position = 2;
    while position + 4 <= bytes.len() {
        if bytes[position] != JPEG_MARKER_PREFIX {
            return None;
        }
        let marker = bytes[position + 1];
        if JPEG_STANDALONE_MARKERS.contains(&marker) || marker == JPEG_MARKER_PREFIX {
            position += if marker == JPEG_MARKER_PREFIX { 1 } else { 2 };
            continue;
        }
        let length = u16::from_be_bytes([bytes[position + 2], bytes[position + 3]]) as usize;
        if JPEG_SOF_MARKERS.contains(&marker) {
            return bytes.get(position + JPEG_SOF_COMPONENTS_OFFSET + 2).copied();
        }
        position += 2 + length;
    }
    None
}

// Embeds a decoded image as Flate compressed samples, with alpha as a soft mask.
fn embed_decoded(document: &mut Document, decoded: DynamicImage) -> EmbeddedImage {
    let (width, height) = (decoded.width(), decoded.height());
    let has_alpha = decoded.color().has_alpha();
    let is_gray = !decoded.color().has_color();

    let soft_mask = has_alpha.then(|| {
        let alpha: Vec<u8> = decoded.to_luma_alpha8().pixels().map(|pixel| pixel.0[1]).collect();
        add_flate_image(document, width, height, "DeviceGray", alpha, None)
    });
    let (color_space, samples) = if is_gray {
        ("DeviceGray", decoded.to_luma8().into_raw())
    } else {
        ("DeviceRGB", decoded.to_rgb8().into_raw())
    };
    let id = add_flate_image(document, width, height, color_space, samples, soft_mask);
    EmbeddedImage { id, width, height }
}

fn add_flate_image(
    document: &mut Document,
    width: u32,
    height: u32,
    color_space: &str,
    samples: Vec<u8>,
    soft_mask: Option<ObjectId>,
) -> ObjectId {
    let mut dict = dictionary! {
        "Type" => "XObject",
        "Subtype" => "Image",
        "Width" => width as i64,
        "Height" => height as i64,
        "ColorSpace" => color_space,
        "BitsPerComponent" => 8,
    };
    if let Some(mask_id) = soft_mask {
        dict.set("SMask", mask_id);
    }
    let mut stream = Stream::new(dict, samples);
    // Compression only fails for already filtered streams, which this one is not.
    let _ = stream.compress();
    document.add_object(stream)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgb, RgbImage, Rgba, RgbaImage};

    fn encoded(image: DynamicImage, format: RasterFormat) -> Vec<u8> {
        let mut bytes = Vec::new();
        image.write_to(&mut Cursor::new(&mut bytes), format).unwrap();
        bytes
    }

    #[test]
    fn reads_jpeg_component_count() {
        let bytes = encoded(DynamicImage::ImageRgb8(RgbImage::from_pixel(4, 4, Rgb([1, 2, 3]))), RasterFormat::Jpeg);
        assert_eq!(jpeg_component_count(&bytes), Some(RGB_COMPONENTS));
        assert_eq!(jpeg_component_count(b"not a jpeg"), None);
    }

    #[test]
    fn embeds_png_bytes_with_their_alpha_as_a_soft_mask() {
        let png = encoded(DynamicImage::ImageRgba8(RgbaImage::from_pixel(6, 3, Rgba([9, 9, 9, 100]))), RasterFormat::Png);
        let mut document = Document::with_version("1.7");
        let embedded = embed_image_bytes(&mut document, png).unwrap();
        assert_eq!((embedded.width, embedded.height), (6, 3));
        let stream = document.get_object(embedded.id).unwrap().as_stream().unwrap();
        assert!(stream.dict.has(b"SMask"));
    }

    #[test]
    fn rejects_bytes_that_are_not_an_image() {
        let mut document = Document::with_version("1.7");
        assert!(embed_image_bytes(&mut document, b"plain text".to_vec()).is_err());
    }
}
