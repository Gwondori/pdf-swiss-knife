// Image to PDF. Each image becomes one page; rotation is applied through the page
// transform so JPEG data is embedded untouched.
use std::io::Cursor;
use std::path::Path;

use image::{DynamicImage, ImageFormat as RasterFormat, ImageReader};
use lopdf::content::{Content, Operation};
use lopdf::{dictionary, Document, Object, ObjectId, Stream};

use crate::core::error::{AppError, AppResult};
use crate::core::fs_util::{file_stem_or, require_dir, unique_path};
use crate::pdf::config::{
    A4_HEIGHT_MM, A4_WIDTH_MM, MM_PER_INCH, OUTPUT_PDF_VERSION, PDF_EXTENSION, POINTS_PER_INCH, POINTS_PER_PIXEL,
};
use crate::pdf::model::dto::{ImageSource, ImageToPdfOutput, ImageToPdfRequest, OperationResult, PageSizeMode};
use crate::pdf::service::document_io::save_compact;
use crate::pdf::service::page_composer::normalize_rotation;

const IMAGE_NAME: &str = "Im0";
const DEFAULT_STEM: &str = "image";

// JPEG markers used to read the component count from the frame header.
const JPEG_MARKER_PREFIX: u8 = 0xFF;
const JPEG_SOF_MARKERS: [u8; 13] = [0xC0, 0xC1, 0xC2, 0xC3, 0xC5, 0xC6, 0xC7, 0xC9, 0xCA, 0xCB, 0xCD, 0xCE, 0xCF];
const JPEG_STANDALONE_MARKERS: std::ops::RangeInclusive<u8> = 0xD0..=0xD9;
const JPEG_SOF_COMPONENTS_OFFSET: usize = 7;
const GRAY_COMPONENTS: u8 = 1;
const RGB_COMPONENTS: u8 = 3;

pub fn convert(request: &ImageToPdfRequest) -> AppResult<OperationResult> {
    if request.images.is_empty() {
        return Err(AppError::InvalidArgument("no images selected".into()));
    }
    match &request.output {
        ImageToPdfOutput::Merge { output_path } => {
            let mut document = build_document(&request.images, &request.page_size)?;
            save_compact(&mut document, Path::new(output_path))?;
            log::info!("converted {} images into {}", request.images.len(), output_path);
            Ok(OperationResult { output_paths: vec![output_path.clone()] })
        }
        ImageToPdfOutput::Split { output_dir } => {
            let dir = Path::new(output_dir);
            require_dir(dir)?;
            let mut output_paths = Vec::with_capacity(request.images.len());
            for image in &request.images {
                let mut document = build_document(std::slice::from_ref(image), &request.page_size)?;
                let stem = file_stem_or(Path::new(&image.path), DEFAULT_STEM);
                let path = unique_path(dir, &stem, PDF_EXTENSION);
                save_compact(&mut document, &path)?;
                output_paths.push(path.to_string_lossy().into_owned());
            }
            log::info!("converted {} images into separate PDFs in {}", output_paths.len(), output_dir);
            Ok(OperationResult { output_paths })
        }
    }
}

pub fn build_document(images: &[ImageSource], page_size: &PageSizeMode) -> AppResult<Document> {
    let mut document = Document::with_version(OUTPUT_PDF_VERSION);
    let pages_id = document.new_object_id();
    let mut kids = Vec::with_capacity(images.len());

    for image in images {
        let rotation = normalize_rotation(image.rotation)?;
        let embedded = embed_image(&mut document, Path::new(&image.path))?;
        let layout = layout_page(embedded.width as f32, embedded.height as f32, rotation, page_size);
        let content = Content {
            operations: vec![
                Operation::new("q", vec![]),
                Operation::new("cm", layout.matrix.iter().map(|&value| value.into()).collect()),
                Operation::new("Do", vec![Object::Name(IMAGE_NAME.as_bytes().to_vec())]),
                Operation::new("Q", vec![]),
            ],
        };
        let content_id = document.add_object(Stream::new(dictionary! {}, content.encode()?));
        let page_id = document.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.into(), 0.into(), layout.page_width.into(), layout.page_height.into()],
            "Contents" => content_id,
            "Resources" => dictionary! { "XObject" => dictionary! { IMAGE_NAME => embedded.id } },
        });
        kids.push(Object::Reference(page_id));
    }

    let count = kids.len() as i64;
    document.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => count }),
    );
    let catalog_id = document.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
    document.trailer.set("Root", catalog_id);
    Ok(document)
}

#[derive(Debug, PartialEq)]
struct PageLayout {
    page_width: f32,
    page_height: f32,
    // PDF `cm` matrix mapping the image unit square onto the page.
    matrix: [f32; 6],
}

// Places an image of `width` x `height` pixels rotated clockwise by `rotation` degrees.
fn layout_page(width: f32, height: f32, rotation: i32, page_size: &PageSizeMode) -> PageLayout {
    let quarter_turn = rotation % 180 != 0;
    let (shown_width, shown_height) = if quarter_turn { (height, width) } else { (width, height) };

    let (page_width, page_height, x, y, box_width, box_height) = match page_size {
        PageSizeMode::Original => {
            let (w, h) = (shown_width * POINTS_PER_PIXEL, shown_height * POINTS_PER_PIXEL);
            (w, h, 0.0, 0.0, w, h)
        }
        PageSizeMode::A4Fit { margin_mm } => {
            let to_points = |mm: f32| mm / MM_PER_INCH * POINTS_PER_INCH;
            let (short, long) = (to_points(A4_WIDTH_MM), to_points(A4_HEIGHT_MM));
            // Landscape images get a landscape page.
            let (page_width, page_height) = if shown_width > shown_height { (long, short) } else { (short, long) };
            let margin = to_points(margin_mm.max(0.0));
            let usable_width = (page_width - 2.0 * margin).max(1.0);
            let usable_height = (page_height - 2.0 * margin).max(1.0);
            let scale = (usable_width / shown_width).min(usable_height / shown_height);
            let (w, h) = (shown_width * scale, shown_height * scale);
            (page_width, page_height, (page_width - w) / 2.0, (page_height - h) / 2.0, w, h)
        }
    };

    let matrix = match rotation {
        90 => [0.0, -box_height, box_width, 0.0, x, y + box_height],
        180 => [-box_width, 0.0, 0.0, -box_height, x + box_width, y + box_height],
        270 => [0.0, box_height, -box_width, 0.0, x + box_width, y],
        _ => [box_width, 0.0, 0.0, box_height, x, y],
    };
    PageLayout { page_width, page_height, matrix }
}

struct EmbeddedImage {
    id: ObjectId,
    width: u32,
    height: u32,
}

fn embed_image(document: &mut Document, path: &Path) -> AppResult<EmbeddedImage> {
    let bytes = std::fs::read(path)?;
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

    fn write_png(path: &Path, width: u32, height: u32, alpha: bool) {
        if alpha {
            RgbaImage::from_pixel(width, height, Rgba([10, 20, 30, 128])).save(path).unwrap();
        } else {
            RgbImage::from_pixel(width, height, Rgb([10, 20, 30])).save(path).unwrap();
        }
    }

    fn source(path: &Path, rotation: i32) -> ImageSource {
        ImageSource { path: path.to_string_lossy().into_owned(), rotation }
    }

    #[test]
    fn original_layout_swaps_sides_for_quarter_turns() {
        let layout = layout_page(40.0, 20.0, 90, &PageSizeMode::Original);
        assert_eq!((layout.page_width, layout.page_height), (20.0, 40.0));
        assert_eq!(layout.matrix, [0.0, -40.0, 20.0, 0.0, 0.0, 40.0]);
    }

    #[test]
    fn a4_fit_centres_and_picks_orientation() {
        let layout = layout_page(400.0, 200.0, 0, &PageSizeMode::A4Fit { margin_mm: 0.0 });
        assert!(layout.page_width > layout.page_height);
        let [width, _, _, height, x, y] = layout.matrix;
        assert!((width / height - 2.0).abs() < 1e-3);
        assert!((x * 2.0 + width - layout.page_width).abs() < 1e-3);
        assert!((y * 2.0 + height - layout.page_height).abs() < 1e-3);
    }

    #[test]
    fn reads_jpeg_component_count() {
        let mut bytes = Vec::new();
        RgbImage::from_pixel(4, 4, Rgb([1, 2, 3]))
            .write_to(&mut Cursor::new(&mut bytes), RasterFormat::Jpeg)
            .unwrap();
        assert_eq!(jpeg_component_count(&bytes), Some(RGB_COMPONENTS));
        assert_eq!(jpeg_component_count(b"not a jpeg"), None);
    }

    #[test]
    fn builds_one_page_per_image_with_soft_mask() {
        let dir = tempfile::tempdir().unwrap();
        let (a, b) = (dir.path().join("a.png"), dir.path().join("b.png"));
        write_png(&a, 30, 10, true);
        write_png(&b, 10, 10, false);
        let document = build_document(&[source(&a, 90), source(&b, 0)], &PageSizeMode::Original).unwrap();
        assert_eq!(document.get_pages().len(), 2);
        let has_soft_mask = document
            .objects
            .values()
            .filter_map(|object| object.as_stream().ok())
            .any(|stream| stream.dict.has(b"SMask"));
        assert!(has_soft_mask);
    }

    #[test]
    fn split_output_writes_one_file_per_image() {
        let dir = tempfile::tempdir().unwrap();
        let (a, b) = (dir.path().join("a.jpg"), dir.path().join("b.png"));
        RgbImage::from_pixel(8, 8, Rgb([200, 10, 10])).save(&a).unwrap();
        write_png(&b, 8, 8, false);
        let request = ImageToPdfRequest {
            images: vec![source(&a, 0), source(&b, 180)],
            page_size: PageSizeMode::A4Fit { margin_mm: 10.0 },
            output: ImageToPdfOutput::Split { output_dir: dir.path().to_string_lossy().into_owned() },
        };
        let result = convert(&request).unwrap();
        assert_eq!(result.output_paths.len(), 2);
        assert!(result.output_paths.iter().all(|path| Document::load(path).is_ok()));
    }

    #[test]
    fn rejects_empty_image_list() {
        let request = ImageToPdfRequest {
            images: vec![],
            page_size: PageSizeMode::Original,
            output: ImageToPdfOutput::Merge { output_path: "o.pdf".into() },
        };
        assert!(convert(&request).is_err());
    }
}
