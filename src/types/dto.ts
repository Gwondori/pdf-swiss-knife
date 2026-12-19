// Mirrors src-tauri/src/pdf/model/dto.rs. Keep both sides in sync.

export interface PdfSource {
    path: string;
    password?: string;
}

export interface ImageSource {
    path: string;
    rotation: number;
}

export type PageSizeMode = { kind: "original" } | { kind: "a4Fit"; marginMm: number };

export type ImageToPdfOutput = { kind: "merge"; outputPath: string } | { kind: "split"; outputDir: string };

export interface ImageToPdfRequest {
    images: ImageSource[];
    pageSize: PageSizeMode;
    output: ImageToPdfOutput;
}

export interface MergeRequest {
    sources: PdfSource[];
    outputPath: string;
}

export type SplitMode = { kind: "eachPage" } | { kind: "everyN"; count: number } | { kind: "ranges"; ranges: string };

export interface SplitRequest {
    source: PdfSource;
    mode: SplitMode;
    outputDir: string;
}

// `source` is an index into PageEditRequest.sources.
export type PageOperation = { kind: "source"; source: number; page: number; rotation: number } | { kind: "blank" };

export interface PageEditRequest {
    sources: PdfSource[];
    pages: PageOperation[];
    outputPath: string;
}

export type Anchor =
    | "topLeft"
    | "topCenter"
    | "topRight"
    | "middleLeft"
    | "center"
    | "middleRight"
    | "bottomLeft"
    | "bottomCenter"
    | "bottomRight";

// A text watermark is drawn into a PNG by the webview and sent as `png`.
export type WatermarkImage = { kind: "file"; path: string } | { kind: "png"; dataBase64: string };

export interface WatermarkRequest {
    source: PdfSource;
    image: WatermarkImage;
    anchor: Anchor;
    // Width of the watermark as a share of the page width.
    widthPercent: number;
    opacityPercent: number;
    // Counter-clockwise.
    rotationDegrees: number;
    marginMm: number;
    pages?: string;
    outputPath: string;
}

export interface PageNumberRequest {
    source: PdfSource;
    // "{n}" becomes the page's number, "{total}" the last number.
    template: string;
    anchor: Anchor;
    // In points.
    fontSize: number;
    marginMm: number;
    startNumber: number;
    pages?: string;
    outputPath: string;
}

export type CompressLevel = "lossless" | "low" | "medium" | "high";

export interface CompressRequest {
    source: PdfSource;
    level: CompressLevel;
    outputPath: string;
}

export interface EncryptRequest {
    source: PdfSource;
    userPassword: string;
    ownerPassword?: string;
    allowPrint: boolean;
    allowCopy: boolean;
    allowModify: boolean;
    outputPath: string;
}

export interface DecryptRequest {
    source: PdfSource;
    outputPath: string;
}

export type ImageFormat = "png" | "jpeg";

export interface PdfToImageRequest {
    source: PdfSource;
    dpi: number;
    format: ImageFormat;
    pages?: string;
    outputDir: string;
}

export interface PageThumbnailRequest {
    source: PdfSource;
    pages: number[];
    maxWidth: number;
}

export interface PdfInfo {
    pageCount: number;
    encrypted: boolean;
    needsPassword: boolean;
    fileSize: number;
}

export interface OperationResult {
    outputPaths: string[];
}

export interface CompressResult {
    outputPath: string;
    originalSize: number;
    compressedSize: number;
}

export interface PageThumbnail {
    page: number;
    dataUrl: string;
    // Size of the page as it is displayed, in points.
    pageWidth: number;
    pageHeight: number;
}

export type AppErrorCode = "io" | "pdf" | "image" | "invalidPassword" | "invalidArgument" | "render" | "task";

export interface AppError {
    code: AppErrorCode;
    message: string;
}
