// PDF to image export.
use std::path::Path;

use image::DynamicImage;

use crate::core::error::{AppError, AppResult};
use crate::core::fs_util::{file_stem_or, index_width, require_dir, unique_path};
use crate::core::image_codec::{encode_jpeg, encode_png};
use crate::pdf::adapter::rasterizer::{HayroRasterizer, PageRasterizer};
use crate::pdf::config::{MAX_RENDER_DPI, MIN_RENDER_DPI, POINTS_PER_INCH, RENDER_JPEG_QUALITY};
use crate::pdf::model::dto::{ImageFormat, OperationResult, PdfToImageRequest};
use crate::pdf::service::page_range::parse_pages;

const DEFAULT_STEM: &str = "page";
// The rasterizer addresses pixels with u16 coordinates.
const MAX_BITMAP_SIDE: f32 = u16::MAX as f32;

pub fn pdf_to_images(request: &PdfToImageRequest) -> AppResult<OperationResult> {
    if !(MIN_RENDER_DPI..=MAX_RENDER_DPI).contains(&request.dpi) {
        return Err(AppError::InvalidArgument(format!(
            "DPI must be between {MIN_RENDER_DPI} and {MAX_RENDER_DPI}"
        )));
    }
    let output_dir = Path::new(&request.output_dir);
    require_dir(output_dir)?;
    let bytes = std::fs::read(&request.source.path)?;
    let rasterizer = HayroRasterizer::open(bytes, request.source.password.as_deref())?;
    let stem = file_stem_or(Path::new(&request.source.path), DEFAULT_STEM);
    let output_paths = render_pages(&rasterizer, request, output_dir, &stem)?;
    log::info!("rendered {} pages of {} at {} DPI", output_paths.len(), request.source.path, request.dpi);
    Ok(OperationResult { output_paths })
}

// Scale that renders the page at `dpi`, reduced if the bitmap would exceed the rasterizer limit.
pub fn scale_for(page_size: (f32, f32), dpi: u32) -> f32 {
    let scale = dpi as f32 / POINTS_PER_INCH;
    let longest = page_size.0.max(page_size.1).max(1.0);
    scale.min(MAX_BITMAP_SIDE / longest)
}

fn render_pages(
    rasterizer: &dyn PageRasterizer,
    request: &PdfToImageRequest,
    output_dir: &Path,
    stem: &str,
) -> AppResult<Vec<String>> {
    let pages = parse_pages(request.pages.as_deref(), rasterizer.page_count())?;
    let width = index_width(rasterizer.page_count() as usize);
    let mut output_paths = Vec::with_capacity(pages.len());
    for page_number in pages {
        let index = page_number - 1;
        let scale = scale_for(rasterizer.page_size(index)?, request.dpi);
        let bitmap = DynamicImage::ImageRgba8(rasterizer.render_page(index, scale)?);
        let bytes = match request.format {
            ImageFormat::Png => encode_png(&bitmap)?,
            ImageFormat::Jpeg => encode_jpeg(&bitmap, RENDER_JPEG_QUALITY)?,
        };
        let name = format!("{stem}_p{page_number:0width$}");
        let path = unique_path(output_dir, &name, request.format.extension());
        std::fs::write(&path, bytes)?;
        output_paths.push(path.to_string_lossy().into_owned());
    }
    Ok(output_paths)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pdf::model::dto::PdfSource;
    use crate::pdf::service::test_support::write_sample;
    use image::{Rgba, RgbaImage};

    struct FakeRasterizer;

    impl PageRasterizer for FakeRasterizer {
        fn page_count(&self) -> u32 {
            12
        }
        fn page_size(&self, _index: u32) -> AppResult<(f32, f32)> {
            Ok((72.0, 144.0))
        }
        fn render_page(&self, _index: u32, scale: f32) -> AppResult<RgbaImage> {
            Ok(RgbaImage::from_pixel((72.0 * scale) as u32, (144.0 * scale) as u32, Rgba([255; 4])))
        }
    }

    fn request(dir: &Path, format: ImageFormat, pages: Option<&str>) -> PdfToImageRequest {
        PdfToImageRequest {
            source: PdfSource { path: dir.join("doc.pdf").to_string_lossy().into_owned(), password: None },
            dpi: 144,
            format,
            pages: pages.map(str::to_owned),
            output_dir: dir.to_string_lossy().into_owned(),
        }
    }

    #[test]
    fn scale_is_capped_for_huge_pages() {
        assert_eq!(scale_for((72.0, 72.0), 144), 2.0);
        assert!(scale_for((20_000.0, 100.0), 600) * 20_000.0 <= MAX_BITMAP_SIDE);
    }

    #[test]
    fn writes_selected_pages_with_padded_names() {
        let dir = tempfile::tempdir().unwrap();
        let request = request(dir.path(), ImageFormat::Jpeg, Some("2,11"));
        let paths = render_pages(&FakeRasterizer, &request, dir.path(), "doc").unwrap();
        assert_eq!(paths.len(), 2);
        assert!(paths[0].ends_with("doc_p02.jpg"));
        let (width, height) = image::image_dimensions(&paths[1]).unwrap();
        assert_eq!((width, height), (144, 288));
    }

    #[test]
    fn renders_a_real_pdf_with_hayro() {
        let dir = tempfile::tempdir().unwrap();
        write_sample(&dir.path().join("doc.pdf"), "P", 2);
        let result = pdf_to_images(&request(dir.path(), ImageFormat::Png, None)).unwrap();
        assert_eq!(result.output_paths.len(), 2);
        let (width, height) = image::image_dimensions(&result.output_paths[0]).unwrap();
        assert_eq!((width, height), (400, 600));
    }

    #[test]
    fn rejects_dpi_out_of_range() {
        let dir = tempfile::tempdir().unwrap();
        let mut bad = request(dir.path(), ImageFormat::Png, None);
        bad.dpi = MAX_RENDER_DPI + 1;
        assert!(pdf_to_images(&bad).is_err());
    }
}
