// Page rasterization behind a trait, so services do not depend on the rendering engine.
use std::sync::Arc;

use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::{LoadPdfError, Pdf};
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::{render, PixmapSettings, RenderCache, RenderSettings};
use image::RgbaImage;

use crate::core::error::{AppError, AppResult};

pub trait PageRasterizer {
    fn page_count(&self) -> u32;
    // Page size in points after rotation and cropping. `index` is 0-based.
    fn page_size(&self, index: u32) -> AppResult<(f32, f32)>;
    fn render_page(&self, index: u32, scale: f32) -> AppResult<RgbaImage>;
}

pub struct HayroRasterizer {
    pdf: Pdf,
    settings: InterpreterSettings,
}

impl HayroRasterizer {
    pub fn open(bytes: Vec<u8>, password: Option<&str>) -> AppResult<Self> {
        let pdf = Pdf::new_with_password(Arc::new(bytes), password.unwrap_or_default()).map_err(map_load_error)?;
        Ok(Self { pdf, settings: InterpreterSettings::default() })
    }

    fn page(&self, index: u32) -> AppResult<&hayro::hayro_syntax::page::Page<'_>> {
        self.pdf
            .pages()
            .get(index as usize)
            .ok_or_else(|| AppError::InvalidArgument(format!("page {} does not exist", index + 1)))
    }
}

impl PageRasterizer for HayroRasterizer {
    fn page_count(&self) -> u32 {
        self.pdf.pages().len() as u32
    }

    fn page_size(&self, index: u32) -> AppResult<(f32, f32)> {
        Ok(self.page(index)?.render_dimensions())
    }

    fn render_page(&self, index: u32, scale: f32) -> AppResult<RgbaImage> {
        let page = self.page(index)?;
        let cache = RenderCache::new();
        let pixmap_settings = PixmapSettings { x_scale: scale, y_scale: scale, bg_color: WHITE };
        let pixmap = render(page, &cache, &self.settings, &RenderSettings::default(), &pixmap_settings);
        let (width, height) = (pixmap.width() as u32, pixmap.height() as u32);
        // The background is opaque white, so premultiplied and straight alpha are identical.
        let pixels = pixmap.take_rgba8(hayro::vello_cpu::peniko::ImageAlphaType::AlphaPremultiplied);
        RgbaImage::from_raw(width, height, pixels)
            .ok_or_else(|| AppError::Render(format!("page {} produced an invalid bitmap", index + 1)))
    }
}

fn map_load_error(error: LoadPdfError) -> AppError {
    match error {
        LoadPdfError::Decryption(_) => AppError::InvalidPassword,
        other => AppError::Render(format!("{other:?}")),
    }
}
