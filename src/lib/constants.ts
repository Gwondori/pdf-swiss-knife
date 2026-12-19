// UI tuning values.
export const THUMBNAIL_WIDTH = 240;
// Page thumbnails are requested in batches so the first pages appear quickly.
export const THUMBNAIL_BATCH_SIZE = 8;
export const DEFAULT_A4_MARGIN_MM = 10;
export const MAX_A4_MARGIN_MM = 50;
export const DEFAULT_SPLIT_EVERY = 2;
export const DEFAULT_RENDER_DPI = 150;
// Must match MIN_RENDER_DPI / MAX_RENDER_DPI in src-tauri/src/pdf/config.rs.
export const MIN_RENDER_DPI = 36;
export const MAX_RENDER_DPI = 600;
export const DPI_PRESETS = [72, 150, 300];
// Badge colours that tell the files of the page editor apart, reused in turn.
export const FILE_COLORS = ["blue", "teal", "grape", "orange", "pink", "lime", "cyan", "red"];

// Watermarks and page numbers. The ranges stay inside the limits of src-tauri/src/pdf/config.rs.
export const MIN_WATERMARK_WIDTH_PERCENT = 5;
export const MAX_WATERMARK_WIDTH_PERCENT = 100;
export const DEFAULT_WATERMARK_WIDTH_PERCENT = 60;
export const MIN_WATERMARK_OPACITY_PERCENT = 5;
export const MAX_WATERMARK_OPACITY_PERCENT = 100;
export const DEFAULT_WATERMARK_OPACITY_PERCENT = 25;
// Degrees to either side of upright. Positive turns counter-clockwise.
export const WATERMARK_ROTATION_LIMIT = 90;
export const DEFAULT_WATERMARK_ROTATION = 45;
export const DEFAULT_WATERMARK_COLOR = "#e03131";
export const WATERMARK_COLOR_SWATCHES = ["#000000", "#868e96", "#e03131", "#e8590c", "#2f9e44", "#1971c2"];
export const DEFAULT_STAMP_MARGIN_MM = 10;
export const MAX_STAMP_MARGIN_MM = 100;
export const MIN_PAGE_NUMBER_FONT_SIZE = 4;
export const MAX_PAGE_NUMBER_FONT_SIZE = 72;
export const DEFAULT_PAGE_NUMBER_FONT_SIZE = 11;
export const DEFAULT_START_NUMBER = 1;
export const MAX_START_NUMBER = 99999;
export const STAMP_PREVIEW_WIDTH = 280;
// Width of the copy of a watermark image shown in the preview.
export const WATERMARK_PREVIEW_IMAGE_WIDTH = 512;
// A text watermark is drawn at this size, then scaled to the page by the backend.
export const TEXT_IMAGE_FONT_PX = 160;
// Longer text is drawn smaller, so the image stays a size every PDF viewer handles.
export const TEXT_IMAGE_MAX_WIDTH = 4096;
export const TEXT_IMAGE_FONT_FAMILY =
    'system-ui, -apple-system, "Segoe UI", "Apple SD Gothic Neo", "Malgun Gothic", "Noto Sans CJK KR", sans-serif';
// Page numbers are set in Helvetica. The preview uses the closest font the system has.
export const PAGE_NUMBER_FONT_FAMILY = "Helvetica, Arial, sans-serif";
