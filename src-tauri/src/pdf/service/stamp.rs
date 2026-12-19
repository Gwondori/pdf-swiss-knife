// Watermarks and page numbers, drawn over the existing page content.
use std::collections::BTreeSet;
use std::path::Path;

use base64::Engine;
use lopdf::content::Operation;
use lopdf::{dictionary, Document, Object};

use crate::core::error::{AppError, AppResult};
use crate::pdf::config::{
    mm_to_points, MAX_OPACITY_PERCENT, MAX_PAGE_NUMBER_FONT_SIZE, MAX_WATERMARK_WIDTH_PERCENT,
    MIN_PAGE_NUMBER_FONT_SIZE, MIN_WATERMARK_WIDTH_PERCENT,
};
use crate::pdf::model::dto::{Anchor, OperationResult, PageNumberRequest, WatermarkImage, WatermarkRequest};
use crate::pdf::service::document_io::{load, save_compact, strip_encryption};
use crate::pdf::service::helvetica;
use crate::pdf::service::image_embed::{embed_image_bytes, embed_image_file};
use crate::pdf::service::page_overlay::{PageFrame, PageOverlay};
use crate::pdf::service::page_range::parse_pages;

// Prefix of the resource names added to a page.
const RESOURCE_PREFIX: &str = "Psk";
const PERCENT: f32 = 100.0;
const NUMBER_PLACEHOLDER: &str = "{n}";
const TOTAL_PLACEHOLDER: &str = "{total}";

pub fn add_watermark(request: &WatermarkRequest) -> AppResult<OperationResult> {
    if !(MIN_WATERMARK_WIDTH_PERCENT..=MAX_WATERMARK_WIDTH_PERCENT).contains(&request.width_percent) {
        return Err(AppError::InvalidArgument(format!(
            "watermark width must be between {MIN_WATERMARK_WIDTH_PERCENT} and {MAX_WATERMARK_WIDTH_PERCENT} percent"
        )));
    }
    if !(0.0..=MAX_OPACITY_PERCENT).contains(&request.opacity_percent) {
        return Err(AppError::InvalidArgument(format!("opacity must be between 0 and {MAX_OPACITY_PERCENT} percent")));
    }
    let margin = checked_margin(request.margin_mm)?;

    let mut document = load(&request.source)?;
    strip_encryption(&mut document);
    let image = match &request.image {
        WatermarkImage::File { path } => embed_image_file(&mut document, Path::new(path))?,
        WatermarkImage::Png { data_base64 } => {
            let bytes = base64::engine::general_purpose::STANDARD
                .decode(data_base64)
                .map_err(|error| AppError::InvalidArgument(format!("watermark image is not valid base64: {error}")))?;
            embed_image_bytes(&mut document, bytes)?
        }
    };
    if image.width == 0 || image.height == 0 {
        return Err(AppError::InvalidArgument("the watermark image is empty".into()));
    }
    let placement = ImagePlacement {
        aspect: image.height as f32 / image.width as f32,
        width_share: request.width_percent / PERCENT,
        rotation_degrees: request.rotation_degrees,
        anchor: request.anchor,
        margin,
    };
    let opacity = request.opacity_percent / PERCENT;
    // One graphics state and one image serve every page.
    let state_id = document.add_object(dictionary! { "Type" => "ExtGState", "ca" => opacity, "CA" => opacity });

    let targets = target_pages(&document, request.pages.as_deref())?;
    for page_number in &targets {
        let page_id = document.get_pages()[page_number];
        let mut overlay = PageOverlay::open(&document, page_id)?;
        let state_name = overlay.register(&document, "ExtGState", RESOURCE_PREFIX, state_id);
        let image_name = overlay.register(&document, "XObject", RESOURCE_PREFIX, image.id);
        let matrix = placement.matrix(&overlay.frame());
        let operations = vec![
            Operation::new("gs", vec![Object::Name(state_name)]),
            Operation::new("cm", matrix.iter().map(|&value| value.into()).collect()),
            Operation::new("Do", vec![Object::Name(image_name)]),
        ];
        overlay.apply(&mut document, operations)?;
    }

    save_compact(&mut document, Path::new(&request.output_path))?;
    log::info!("added a watermark to {} pages of {}", targets.len(), request.source.path);
    Ok(OperationResult { output_paths: vec![request.output_path.clone()] })
}

pub fn add_page_numbers(request: &PageNumberRequest) -> AppResult<OperationResult> {
    if !(MIN_PAGE_NUMBER_FONT_SIZE..=MAX_PAGE_NUMBER_FONT_SIZE).contains(&request.font_size) {
        return Err(AppError::InvalidArgument(format!(
            "font size must be between {MIN_PAGE_NUMBER_FONT_SIZE} and {MAX_PAGE_NUMBER_FONT_SIZE} points"
        )));
    }
    if request.template.trim().is_empty() {
        return Err(AppError::InvalidArgument("the page number text is empty".into()));
    }
    let margin = checked_margin(request.margin_mm)?;

    let mut document = load(&request.source)?;
    strip_encryption(&mut document);
    let font_id = document.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => helvetica::BASE_FONT_NAME,
        "Encoding" => helvetica::ENCODING_NAME,
    });

    // Numbers follow the page order, whatever order the selection was typed in.
    let targets = target_pages(&document, request.pages.as_deref())?;
    let total = u64::from(request.start_number) + targets.len() as u64 - 1;
    for (offset, page_number) in targets.iter().enumerate() {
        let text = fill_template(&request.template, u64::from(request.start_number) + offset as u64, total);
        let text_width = helvetica::text_width(&text, request.font_size)?;
        let text_height = helvetica::cap_height(request.font_size);

        let page_id = document.get_pages()[page_number];
        let mut overlay = PageOverlay::open(&document, page_id)?;
        let font_name = overlay.register(&document, "Font", RESOURCE_PREFIX, font_id);
        let frame = overlay.frame();
        let (centre_x, centre_y) = anchor_centre((frame.width, frame.height), (text_width, text_height), request.anchor, margin);
        let operations = vec![
            Operation::new("g", vec![0.into()]),
            Operation::new("BT", vec![]),
            Operation::new("Tf", vec![Object::Name(font_name), request.font_size.into()]),
            Operation::new("Td", vec![(centre_x - text_width / 2.0).into(), (centre_y - text_height / 2.0).into()]),
            Operation::new("Tj", vec![Object::string_literal(text)]),
            Operation::new("ET", vec![]),
        ];
        overlay.apply(&mut document, operations)?;
    }

    save_compact(&mut document, Path::new(&request.output_path))?;
    log::info!("numbered {} pages of {}", targets.len(), request.source.path);
    Ok(OperationResult { output_paths: vec![request.output_path.clone()] })
}

// Selected page numbers in page order, each once.
fn target_pages(document: &Document, selection: Option<&str>) -> AppResult<BTreeSet<u32>> {
    let page_count = document.get_pages().len() as u32;
    Ok(parse_pages(selection, page_count)?.into_iter().collect())
}

fn checked_margin(margin_mm: f32) -> AppResult<f32> {
    if !margin_mm.is_finite() || margin_mm < 0.0 {
        return Err(AppError::InvalidArgument("the margin must not be negative".into()));
    }
    Ok(mm_to_points(margin_mm))
}

fn fill_template(template: &str, number: u64, total: u64) -> String {
    template
        .replace(NUMBER_PLACEHOLDER, &number.to_string())
        .replace(TOTAL_PLACEHOLDER, &total.to_string())
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Align {
    Start,
    Middle,
    End,
}

impl Anchor {
    fn horizontal(self) -> Align {
        match self {
            Anchor::TopLeft | Anchor::MiddleLeft | Anchor::BottomLeft => Align::Start,
            Anchor::TopCenter | Anchor::Center | Anchor::BottomCenter => Align::Middle,
            Anchor::TopRight | Anchor::MiddleRight | Anchor::BottomRight => Align::End,
        }
    }

    fn vertical(self) -> Align {
        match self {
            Anchor::BottomLeft | Anchor::BottomCenter | Anchor::BottomRight => Align::Start,
            Anchor::MiddleLeft | Anchor::Center | Anchor::MiddleRight => Align::Middle,
            Anchor::TopLeft | Anchor::TopCenter | Anchor::TopRight => Align::End,
        }
    }
}

// Centre of a box of `size` placed at `anchor` on a page of `page` size, `margin` away from
// the edges the anchor touches. All values are in display space points.
fn anchor_centre(page: (f32, f32), size: (f32, f32), anchor: Anchor, margin: f32) -> (f32, f32) {
    let along = |align: Align, page_length: f32, length: f32| match align {
        Align::Start => margin + length / 2.0,
        Align::Middle => page_length / 2.0,
        Align::End => page_length - margin - length / 2.0,
    };
    (along(anchor.horizontal(), page.0, size.0), along(anchor.vertical(), page.1, size.1))
}

struct ImagePlacement {
    // Image height divided by its width.
    aspect: f32,
    // Image width divided by the page width.
    width_share: f32,
    // Counter-clockwise.
    rotation_degrees: f32,
    anchor: Anchor,
    margin: f32,
}

impl ImagePlacement {
    // `cm` matrix that maps the unit square of the image onto the page, turned about its
    // centre. The box around the turned image is what the anchor and the margin apply to.
    fn matrix(&self, frame: &PageFrame) -> [f32; 6] {
        let width = frame.width * self.width_share;
        let height = width * self.aspect;
        let (sin, cos) = self.rotation_degrees.to_radians().sin_cos();
        let bounds = ((width * cos).abs() + (height * sin).abs(), (width * sin).abs() + (height * cos).abs());
        let (centre_x, centre_y) = anchor_centre((frame.width, frame.height), bounds, self.anchor, self.margin);
        [
            width * cos,
            width * sin,
            -height * sin,
            height * cos,
            centre_x - (width * cos - height * sin) / 2.0,
            centre_y - (width * sin + height * cos) / 2.0,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::image_codec::encode_png;
    use crate::pdf::adapter::rasterizer::{HayroRasterizer, PageRasterizer};
    use crate::pdf::model::dto::PdfSource;
    use crate::pdf::service::test_support::{blank_document, page_id, page_labels, write_sample};
    use image::{DynamicImage, Rgba, RgbaImage};
    use lopdf::content::Content;

    const BLACK: [u8; 4] = [0, 0, 0, 255];
    // Channel value at or below which a rendered pixel counts as inked.
    const DARK: u8 = 100;

    fn source(path: &Path) -> PdfSource {
        PdfSource { path: path.to_string_lossy().into_owned(), password: None }
    }

    fn png_base64(width: u32, height: u32, pixel: [u8; 4]) -> String {
        let image = DynamicImage::ImageRgba8(RgbaImage::from_pixel(width, height, Rgba(pixel)));
        base64::engine::general_purpose::STANDARD.encode(encode_png(&image).unwrap())
    }

    fn watermark_request(input: &Path, output: &Path, anchor: Anchor) -> WatermarkRequest {
        WatermarkRequest {
            source: source(input),
            image: WatermarkImage::Png { data_base64: png_base64(8, 8, BLACK) },
            anchor,
            width_percent: 20.0,
            opacity_percent: 100.0,
            rotation_degrees: 0.0,
            margin_mm: 0.0,
            pages: None,
            output_path: output.to_string_lossy().into_owned(),
        }
    }

    fn number_request(input: &Path, output: &Path) -> PageNumberRequest {
        PageNumberRequest {
            source: source(input),
            template: "{n} / {total}".into(),
            anchor: Anchor::BottomCenter,
            font_size: 12.0,
            margin_mm: 10.0,
            start_number: 1,
            pages: None,
            output_path: output.to_string_lossy().into_owned(),
        }
    }

    // Renders the first page at one pixel per point.
    fn render(path: &Path) -> RgbaImage {
        let rasterizer = HayroRasterizer::open(std::fs::read(path).unwrap(), None).unwrap();
        rasterizer.render_page(0, 1.0).unwrap()
    }

    // The render has its origin at the top-left; `x` and `y` are shares of its width and height.
    fn is_dark(image: &RgbaImage, x: f32, y: f32) -> bool {
        let pixel = image.get_pixel((image.width() as f32 * x) as u32, (image.height() as f32 * y) as u32);
        pixel.0[..3].iter().all(|&channel| channel <= DARK)
    }

    fn has_ink(image: &RgbaImage, x_range: std::ops::Range<f32>, y_range: std::ops::Range<f32>) -> bool {
        let (width, height) = (image.width() as f32, image.height() as f32);
        let columns = (width * x_range.start) as u32..(width * x_range.end) as u32;
        let rows = (height * y_range.start) as u32..(height * y_range.end) as u32;
        rows.flat_map(|y| columns.clone().map(move |x| (x, y)))
            .any(|(x, y)| image.get_pixel(x, y).0[..3].iter().all(|&channel| channel <= DARK))
    }

    // Texts shown on a page, in drawing order.
    fn shown_texts(document: &Document, page_number: u32) -> Vec<String> {
        let content = Content::decode(&document.get_page_content(page_id(document, page_number))).unwrap();
        content
            .operations
            .iter()
            .filter(|operation| operation.operator == "Tj")
            .map(|operation| String::from_utf8_lossy(operation.operands[0].as_str().unwrap()).into_owned())
            .collect()
    }

    #[test]
    fn anchors_keep_the_margin_from_the_edges_they_touch() {
        let (page, size) = ((200.0, 300.0), (40.0, 20.0));
        assert_eq!(anchor_centre(page, size, Anchor::BottomLeft, 10.0), (30.0, 20.0));
        assert_eq!(anchor_centre(page, size, Anchor::TopRight, 10.0), (170.0, 280.0));
        assert_eq!(anchor_centre(page, size, Anchor::Center, 10.0), (100.0, 150.0));
        assert_eq!(anchor_centre(page, size, Anchor::TopCenter, 0.0), (100.0, 290.0));
        assert_eq!(anchor_centre(page, size, Anchor::MiddleLeft, 5.0), (25.0, 150.0));
    }

    #[test]
    fn a_turned_image_stays_inside_the_page() {
        let frame = PageFrame { width: 200.0, height: 300.0, to_user_space: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0] };
        let placement = ImagePlacement { aspect: 0.5, width_share: 0.5, rotation_degrees: 90.0, anchor: Anchor::BottomLeft, margin: 10.0 };
        let matrix = placement.matrix(&frame);
        let corners = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)]
            .map(|(x, y)| (matrix[0] * x + matrix[2] * y + matrix[4], matrix[1] * x + matrix[3] * y + matrix[5]));
        let left = corners.iter().map(|corner| corner.0).fold(f32::MAX, f32::min);
        let bottom = corners.iter().map(|corner| corner.1).fold(f32::MAX, f32::min);
        let right = corners.iter().map(|corner| corner.0).fold(f32::MIN, f32::max);
        let top = corners.iter().map(|corner| corner.1).fold(f32::MIN, f32::max);
        // A 100 x 50 image turned by a quarter covers 50 x 100, ten points in from the corner.
        assert!((left - 10.0).abs() < 1e-3 && (bottom - 10.0).abs() < 1e-3);
        assert!((right - 60.0).abs() < 1e-3 && (top - 110.0).abs() < 1e-3);
    }

    #[test]
    fn fills_the_number_and_the_total() {
        assert_eq!(fill_template("Page {n} of {total}", 3, 12), "Page 3 of 12");
        assert_eq!(fill_template("- {n} -", 7, 9), "- 7 -");
        assert_eq!(fill_template("fixed", 1, 1), "fixed");
    }

    #[test]
    fn numbers_the_selected_pages_in_page_order() {
        let dir = tempfile::tempdir().unwrap();
        let (input, output) = (dir.path().join("in.pdf"), dir.path().join("out.pdf"));
        write_sample(&input, "P", 4);
        let mut request = number_request(&input, &output);
        // The cover is skipped and the selection is typed out of order.
        request.pages = Some("4, 2-3".into());
        request.start_number = 5;
        add_page_numbers(&request).unwrap();

        let document = Document::load(&output).unwrap();
        assert_eq!(page_labels(&document), vec!["P1", "P2", "P3", "P4"]);
        assert_eq!(shown_texts(&document, 1), vec!["P1"]);
        assert_eq!(shown_texts(&document, 2), vec!["P2", "5 / 7"]);
        assert_eq!(shown_texts(&document, 3), vec!["P3", "6 / 7"]);
        assert_eq!(shown_texts(&document, 4), vec!["P4", "7 / 7"]);
    }

    #[test]
    fn page_numbers_are_drawn_where_the_anchor_says() {
        let dir = tempfile::tempdir().unwrap();
        let (input, output) = (dir.path().join("in.pdf"), dir.path().join("out.pdf"));
        blank_document(1, 0).save(&input).unwrap();
        let mut request = number_request(&input, &output);
        request.font_size = 24.0;
        add_page_numbers(&request).unwrap();

        let image = render(&output);
        assert!(has_ink(&image, 0.3..0.7, 0.8..1.0));
        assert!(!has_ink(&image, 0.0..1.0, 0.0..0.8));
        assert!(!has_ink(&image, 0.0..0.2, 0.8..1.0));
    }

    #[test]
    fn page_number_text_keeps_parentheses_and_rejects_other_scripts() {
        let dir = tempfile::tempdir().unwrap();
        let (input, output) = (dir.path().join("in.pdf"), dir.path().join("out.pdf"));
        write_sample(&input, "P", 1);
        let mut request = number_request(&input, &output);
        request.template = "({n}) \\".into();
        add_page_numbers(&request).unwrap();
        assert_eq!(shown_texts(&Document::load(&output).unwrap(), 1), vec!["P1", "(1) \\"]);

        request.template = "{n}쪽".into();
        assert!(matches!(add_page_numbers(&request), Err(AppError::InvalidArgument(_))));
    }

    #[test]
    fn watermark_lands_in_the_displayed_corner_whatever_the_page_rotation() {
        let dir = tempfile::tempdir().unwrap();
        for rotation in [0, 90, 180, 270] {
            let (input, output) = (dir.path().join(format!("in{rotation}.pdf")), dir.path().join(format!("out{rotation}.pdf")));
            blank_document(1, rotation).save(&input).unwrap();
            add_watermark(&watermark_request(&input, &output, Anchor::TopLeft)).unwrap();

            let image = render(&output);
            // The stamp takes a fifth of the width, so a tenth in from the top-left is inside it.
            assert!(is_dark(&image, 0.1, 0.05), "top-left at rotation {rotation}");
            assert!(!is_dark(&image, 0.9, 0.05), "top-right at rotation {rotation}");
            assert!(!is_dark(&image, 0.1, 0.95), "bottom-left at rotation {rotation}");
            assert!(!is_dark(&image, 0.9, 0.95), "bottom-right at rotation {rotation}");
        }
    }

    #[test]
    fn watermark_respects_opacity_and_page_selection() {
        let dir = tempfile::tempdir().unwrap();
        let (input, output) = (dir.path().join("in.pdf"), dir.path().join("out.pdf"));
        blank_document(2, 0).save(&input).unwrap();
        let mut request = watermark_request(&input, &output, Anchor::Center);
        request.opacity_percent = 50.0;
        request.pages = Some("2".into());
        add_watermark(&request).unwrap();

        let rasterizer = HayroRasterizer::open(std::fs::read(&output).unwrap(), None).unwrap();
        let untouched = rasterizer.render_page(0, 1.0).unwrap();
        assert_eq!(untouched.get_pixel(untouched.width() / 2, untouched.height() / 2).0[..3], [255, 255, 255]);
        // Half-transparent black over white is mid grey.
        let stamped = rasterizer.render_page(1, 1.0).unwrap();
        let centre = stamped.get_pixel(stamped.width() / 2, stamped.height() / 2).0[0];
        assert!((100..=155).contains(&centre), "centre channel was {centre}");
    }

    #[test]
    fn watermark_keeps_the_page_content_and_shares_one_image() {
        let dir = tempfile::tempdir().unwrap();
        let (input, output) = (dir.path().join("in.pdf"), dir.path().join("out.pdf"));
        write_sample(&input, "P", 3);
        add_watermark(&watermark_request(&input, &output, Anchor::Center)).unwrap();

        let document = Document::load(&output).unwrap();
        assert_eq!(page_labels(&document), vec!["P1", "P2", "P3"]);
        let images = document
            .objects
            .values()
            .filter_map(|object| object.as_stream().ok())
            .filter(|stream| stream.dict.get(b"Subtype").and_then(Object::as_name).map(|name| name == b"Image").unwrap_or(false))
            .count();
        // The image and its soft mask, once for all three pages.
        assert_eq!(images, 2);
    }

    #[test]
    fn watermark_from_an_image_file() {
        let dir = tempfile::tempdir().unwrap();
        let (input, output, seal) = (dir.path().join("in.pdf"), dir.path().join("out.pdf"), dir.path().join("seal.png"));
        blank_document(1, 0).save(&input).unwrap();
        RgbaImage::from_pixel(10, 10, Rgba(BLACK)).save(&seal).unwrap();
        let mut request = watermark_request(&input, &output, Anchor::BottomRight);
        request.image = WatermarkImage::File { path: seal.to_string_lossy().into_owned() };
        add_watermark(&request).unwrap();
        let image = render(&output);
        assert!(is_dark(&image, 0.95, 0.97));
        assert!(!is_dark(&image, 0.05, 0.03));
    }

    #[test]
    fn rejects_values_out_of_range() {
        let dir = tempfile::tempdir().unwrap();
        let (input, output) = (dir.path().join("in.pdf"), dir.path().join("out.pdf"));
        write_sample(&input, "P", 1);

        let mut watermark = watermark_request(&input, &output, Anchor::Center);
        watermark.width_percent = 0.0;
        assert!(add_watermark(&watermark).is_err());
        watermark.width_percent = 50.0;
        watermark.opacity_percent = 120.0;
        assert!(add_watermark(&watermark).is_err());
        watermark.opacity_percent = 50.0;
        watermark.image = WatermarkImage::Png { data_base64: "not base64!".into() };
        assert!(add_watermark(&watermark).is_err());

        let mut numbers = number_request(&input, &output);
        numbers.font_size = 500.0;
        assert!(add_page_numbers(&numbers).is_err());
        numbers.font_size = 12.0;
        numbers.margin_mm = -1.0;
        assert!(add_page_numbers(&numbers).is_err());
        numbers.margin_mm = 10.0;
        numbers.template = "  ".into();
        assert!(add_page_numbers(&numbers).is_err());
        numbers.template = "{n}".into();
        numbers.pages = Some("9".into());
        assert!(add_page_numbers(&numbers).is_err());
    }
}
