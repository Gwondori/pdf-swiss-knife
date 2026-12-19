// Small previews for the UI: PDF pages and source images.
use std::path::Path;

use image::DynamicImage;

use crate::core::error::{AppError, AppResult};
use crate::core::image_codec::{encode_jpeg, encode_png, to_data_url, JPEG_MIME, PNG_MIME};
use crate::pdf::adapter::rasterizer::{HayroRasterizer, PageRasterizer};
use crate::pdf::config::{MAX_THUMBNAIL_WIDTH, MIN_THUMBNAIL_WIDTH, THUMBNAIL_JPEG_QUALITY};
use crate::pdf::model::dto::{PageThumbnail, PageThumbnailRequest};

pub fn page_thumbnails(request: &PageThumbnailRequest) -> AppResult<Vec<PageThumbnail>> {
    let max_width = clamp_width(request.max_width);
    let bytes = std::fs::read(&request.source.path)?;
    let rasterizer = HayroRasterizer::open(bytes, request.source.password.as_deref())?;
    render_thumbnails(&rasterizer, &request.pages, max_width)
}

pub fn image_thumbnail(path: &Path, max_width: u32) -> AppResult<String> {
    let max_width = clamp_width(max_width);
    let thumbnail = image::open(path)?.thumbnail(max_width, max_width);
    // JPEG would paint transparent areas black, so images with an alpha channel stay PNG.
    if thumbnail.color().has_alpha() {
        return Ok(to_data_url(&encode_png(&thumbnail)?, PNG_MIME));
    }
    Ok(to_data_url(&encode_jpeg(&thumbnail, THUMBNAIL_JPEG_QUALITY)?, JPEG_MIME))
}

fn clamp_width(width: u32) -> u32 {
    width.clamp(MIN_THUMBNAIL_WIDTH, MAX_THUMBNAIL_WIDTH)
}

fn render_thumbnails(rasterizer: &dyn PageRasterizer, pages: &[u32], max_width: u32) -> AppResult<Vec<PageThumbnail>> {
    pages
        .iter()
        .map(|&page| {
            let index = page
                .checked_sub(1)
                .ok_or_else(|| AppError::InvalidArgument("page numbers start at 1".into()))?;
            let (page_width, page_height) = rasterizer.page_size(index)?;
            let scale = max_width as f32 / page_width.max(1.0);
            let bitmap = DynamicImage::ImageRgba8(rasterizer.render_page(index, scale)?);
            let data_url = to_data_url(&encode_jpeg(&bitmap, THUMBNAIL_JPEG_QUALITY)?, JPEG_MIME);
            Ok(PageThumbnail { page, data_url, page_width, page_height })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pdf::model::dto::PdfSource;
    use crate::pdf::service::test_support::write_sample;
    use base64::Engine;
    use image::{Rgb, RgbImage, Rgba, RgbaImage};

    #[test]
    fn renders_requested_pages_as_data_urls() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("doc.pdf");
        write_sample(&path, "P", 3);
        let request = PageThumbnailRequest {
            source: PdfSource { path: path.to_string_lossy().into_owned(), password: None },
            pages: vec![3, 1],
            max_width: 100,
        };
        let thumbnails = page_thumbnails(&request).unwrap();
        assert_eq!(thumbnails.iter().map(|thumb| thumb.page).collect::<Vec<_>>(), vec![3, 1]);
        assert!(thumbnails[0].data_url.starts_with("data:image/jpeg;base64,"));
        // The sample pages are 200 x 300 points.
        assert_eq!((thumbnails[0].page_width, thumbnails[0].page_height), (200.0, 300.0));
    }

    #[test]
    fn rejects_page_zero() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("doc.pdf");
        write_sample(&path, "P", 1);
        let request = PageThumbnailRequest {
            source: PdfSource { path: path.to_string_lossy().into_owned(), password: None },
            pages: vec![0],
            max_width: 100,
        };
        assert!(page_thumbnails(&request).is_err());
    }

    #[test]
    fn image_thumbnail_is_a_data_url() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.png");
        RgbImage::from_pixel(500, 300, Rgb([0, 0, 0])).save(&path).unwrap();
        assert!(image_thumbnail(&path, 64).unwrap().starts_with("data:image/jpeg"));
    }

    #[test]
    fn image_thumbnail_keeps_transparency() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("logo.png");
        RgbaImage::from_pixel(200, 100, Rgba([255, 0, 0, 0])).save(&path).unwrap();
        let data_url = image_thumbnail(&path, 64).unwrap();
        let encoded = data_url.strip_prefix("data:image/png;base64,").unwrap();
        let bytes = base64::engine::general_purpose::STANDARD.decode(encoded).unwrap();
        let decoded = image::load_from_memory(&bytes).unwrap().to_rgba8();
        assert_eq!(decoded.width(), 64);
        assert_eq!(decoded.get_pixel(0, 0).0[3], 0);
    }
}
