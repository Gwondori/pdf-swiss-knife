// Contracts exchanged with the frontend over Tauri IPC. Field names are camelCase on the wire.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfSource {
    pub path: String,
    #[serde(default)]
    pub password: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageSource {
    pub path: String,
    // Clockwise degrees, a multiple of 90.
    #[serde(default)]
    pub rotation: i32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PageSizeMode {
    Original,
    #[serde(rename_all = "camelCase")]
    A4Fit { margin_mm: f32 },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ImageToPdfOutput {
    #[serde(rename_all = "camelCase")]
    Merge { output_path: String },
    #[serde(rename_all = "camelCase")]
    Split { output_dir: String },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageToPdfRequest {
    pub images: Vec<ImageSource>,
    pub page_size: PageSizeMode,
    pub output: ImageToPdfOutput,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MergeRequest {
    pub sources: Vec<PdfSource>,
    pub output_path: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SplitMode {
    EachPage,
    EveryN { count: u32 },
    // Comma separated groups such as "1-3,5,8-". Each group becomes one file.
    Ranges { ranges: String },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SplitRequest {
    pub source: PdfSource,
    pub mode: SplitMode,
    pub output_dir: String,
}

// One page of the edited document.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PageOperation {
    // A page taken from one of the request's sources.
    #[serde(rename_all = "camelCase")]
    Source {
        // Index into `PageEditRequest::sources`.
        #[serde(default)]
        source: usize,
        // 1-based page number in that source.
        page: u32,
        // Clockwise degrees added to the page's current rotation.
        #[serde(default)]
        rotation: i32,
    },
    // An empty page, sized like the page before it.
    Blank,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageEditRequest {
    pub sources: Vec<PdfSource>,
    // New page order. Source pages missing from the list are deleted.
    pub pages: Vec<PageOperation>,
    pub output_path: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CompressLevel {
    Lossless,
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompressRequest {
    pub source: PdfSource,
    pub level: CompressLevel,
    pub output_path: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EncryptRequest {
    pub source: PdfSource,
    pub user_password: String,
    #[serde(default)]
    pub owner_password: Option<String>,
    pub allow_print: bool,
    pub allow_copy: bool,
    pub allow_modify: bool,
    pub output_path: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DecryptRequest {
    pub source: PdfSource,
    pub output_path: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ImageFormat {
    Png,
    Jpeg,
}

impl ImageFormat {
    pub fn extension(self) -> &'static str {
        match self {
            ImageFormat::Png => "png",
            ImageFormat::Jpeg => "jpg",
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfToImageRequest {
    pub source: PdfSource,
    pub dpi: u32,
    pub format: ImageFormat,
    // Page selection such as "1-3,5". Empty or missing means every page.
    #[serde(default)]
    pub pages: Option<String>,
    pub output_dir: String,
}

// Where a stamp sits on the page as the reader sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Anchor {
    TopLeft,
    TopCenter,
    TopRight,
    MiddleLeft,
    Center,
    MiddleRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum WatermarkImage {
    // An image file such as a logo, a seal or a scanned signature.
    File { path: String },
    // PNG bytes, base64 encoded. The frontend draws text watermarks this way, so any script
    // and font works without embedding a font in the PDF.
    #[serde(rename_all = "camelCase")]
    Png { data_base64: String },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatermarkRequest {
    pub source: PdfSource,
    pub image: WatermarkImage,
    pub anchor: Anchor,
    // Width of the watermark as a share of the page width, in percent.
    pub width_percent: f32,
    // 0 is invisible, 100 hides what is underneath.
    pub opacity_percent: f32,
    // Counter-clockwise degrees.
    pub rotation_degrees: f32,
    // Distance from the page edges the anchor touches, in millimetres.
    pub margin_mm: f32,
    // Page selection such as "1-3,5". Empty or missing means every page.
    #[serde(default)]
    pub pages: Option<String>,
    pub output_path: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageNumberRequest {
    pub source: PdfSource,
    // Text printed on each page. "{n}" becomes the page's number, "{total}" the last number.
    pub template: String,
    pub anchor: Anchor,
    // In points.
    pub font_size: f32,
    pub margin_mm: f32,
    // Number printed on the first numbered page.
    pub start_number: u32,
    // Pages that get a number, such as "2-". Empty or missing means every page.
    #[serde(default)]
    pub pages: Option<String>,
    pub output_path: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageThumbnailRequest {
    pub source: PdfSource,
    // 1-based page numbers to render.
    pub pages: Vec<u32>,
    pub max_width: u32,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PdfInfo {
    pub page_count: u32,
    pub encrypted: bool,
    pub needs_password: bool,
    pub file_size: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OperationResult {
    pub output_paths: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompressResult {
    pub output_path: String,
    pub original_size: u64,
    pub compressed_size: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageThumbnail {
    pub page: u32,
    pub data_url: String,
    // Size of the page as it is displayed, in points.
    pub page_width: f32,
    pub page_height: f32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deserializes_tagged_enums_from_camel_case() {
        let request: ImageToPdfRequest = serde_json::from_str(
            r#"{"images":[{"path":"a.png","rotation":90}],
                "pageSize":{"kind":"a4Fit","marginMm":10},
                "output":{"kind":"split","outputDir":"/tmp"}}"#,
        )
        .unwrap();
        assert!(matches!(request.page_size, PageSizeMode::A4Fit { margin_mm } if margin_mm == 10.0));
        assert!(matches!(request.output, ImageToPdfOutput::Split { .. }));
        assert_eq!(request.images[0].rotation, 90);
    }

    #[test]
    fn deserializes_page_operations() {
        let request: PageEditRequest = serde_json::from_str(
            r#"{"sources":[{"path":"a.pdf"},{"path":"b.pdf"}],
                "pages":[{"kind":"source","source":1,"page":2,"rotation":90},{"kind":"blank"},{"kind":"source","page":1}],
                "outputPath":"out.pdf"}"#,
        )
        .unwrap();
        assert!(matches!(request.pages[0], PageOperation::Source { source: 1, page: 2, rotation: 90 }));
        assert!(matches!(request.pages[1], PageOperation::Blank));
        assert!(matches!(request.pages[2], PageOperation::Source { source: 0, page: 1, rotation: 0 }));
    }

    #[test]
    fn deserializes_watermark_requests() {
        let request: WatermarkRequest = serde_json::from_str(
            r#"{"source":{"path":"a.pdf"},"image":{"kind":"png","dataBase64":"AAAA"},"anchor":"bottomRight",
                "widthPercent":40,"opacityPercent":30,"rotationDegrees":45,"marginMm":10,"outputPath":"o.pdf"}"#,
        )
        .unwrap();
        assert!(matches!(request.image, WatermarkImage::Png { ref data_base64 } if data_base64 == "AAAA"));
        assert_eq!(request.anchor, Anchor::BottomRight);
        assert!(request.pages.is_none());
    }

    #[test]
    fn optional_password_defaults_to_none() {
        let source: PdfSource = serde_json::from_str(r#"{"path":"a.pdf"}"#).unwrap();
        assert!(source.password.is_none());
    }
}
