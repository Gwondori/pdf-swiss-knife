// Tunable values for the PDF domain, kept in one place instead of scattered literals.

pub const POINTS_PER_INCH: f32 = 72.0;
pub const MM_PER_INCH: f32 = 25.4;

pub fn mm_to_points(mm: f32) -> f32 {
    mm / MM_PER_INCH * POINTS_PER_INCH
}

// ISO 216 A4 in millimetres.
pub const A4_WIDTH_MM: f32 = 210.0;
pub const A4_HEIGHT_MM: f32 = 297.0;

// Image to PDF in "original" mode maps one pixel to one point, as simg2pdf did.
pub const POINTS_PER_PIXEL: f32 = 1.0;

pub const OUTPUT_PDF_VERSION: &str = "1.7";
pub const PDF_EXTENSION: &str = "pdf";

// PDF to image.
pub const MIN_RENDER_DPI: u32 = 36;
pub const MAX_RENDER_DPI: u32 = 600;
pub const RENDER_JPEG_QUALITY: u8 = 90;

// Thumbnails shown in the UI.
pub const MIN_THUMBNAIL_WIDTH: u32 = 32;
pub const MAX_THUMBNAIL_WIDTH: u32 = 1024;
pub const THUMBNAIL_JPEG_QUALITY: u8 = 80;

// Image recompression presets: (longest side in pixels, JPEG quality).
pub const COMPRESS_LOW: (u32, u8) = (2400, 85);
pub const COMPRESS_MEDIUM: (u32, u8) = (1600, 72);
pub const COMPRESS_HIGH: (u32, u8) = (1000, 55);

// Bookmark levels read from a source. Deeper levels are cut, which also bounds the recursion.
pub const MAX_OUTLINE_DEPTH: usize = 64;

// Watermark width, as a share of the page width in percent.
pub const MIN_WATERMARK_WIDTH_PERCENT: f32 = 1.0;
pub const MAX_WATERMARK_WIDTH_PERCENT: f32 = 100.0;
pub const MAX_OPACITY_PERCENT: f32 = 100.0;

// Page numbers, in points.
pub const MIN_PAGE_NUMBER_FONT_SIZE: f32 = 4.0;
pub const MAX_PAGE_NUMBER_FONT_SIZE: f32 = 72.0;
