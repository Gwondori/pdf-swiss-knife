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
