// Typed wrappers around the Rust commands in src-tauri/src/pdf/controller/commands.rs.
import { invoke } from "@tauri-apps/api/core";

import type {
    CompressRequest,
    CompressResult,
    DecryptRequest,
    EncryptRequest,
    ImageToPdfRequest,
    MergeRequest,
    OperationResult,
    PageEditRequest,
    PageNumberRequest,
    PageThumbnail,
    PageThumbnailRequest,
    PdfInfo,
    PdfSource,
    PdfToImageRequest,
    SplitRequest,
    WatermarkRequest,
} from "../types/dto";

export const pdfApi = {
    uniqueOutputPath: (directory: string, stem: string, extension: string) =>
        invoke<string>("unique_output_path", { directory, stem, extension }),
    getPdfInfo: (source: PdfSource) => invoke<PdfInfo>("get_pdf_info", { source }),
    getPageThumbnails: (request: PageThumbnailRequest) => invoke<PageThumbnail[]>("get_page_thumbnails", { request }),
    getImageThumbnail: (path: string, maxWidth: number) => invoke<string>("get_image_thumbnail", { path, maxWidth }),
    imagesToPdf: (request: ImageToPdfRequest) => invoke<OperationResult>("images_to_pdf", { request }),
    mergePdfs: (request: MergeRequest) => invoke<OperationResult>("merge_pdfs", { request }),
    splitPdf: (request: SplitRequest) => invoke<OperationResult>("split_pdf", { request }),
    editPages: (request: PageEditRequest) => invoke<OperationResult>("edit_pages", { request }),
    addWatermark: (request: WatermarkRequest) => invoke<OperationResult>("add_watermark", { request }),
    addPageNumbers: (request: PageNumberRequest) => invoke<OperationResult>("add_page_numbers", { request }),
    compressPdf: (request: CompressRequest) => invoke<CompressResult>("compress_pdf", { request }),
    encryptPdf: (request: EncryptRequest) => invoke<OperationResult>("encrypt_pdf", { request }),
    decryptPdf: (request: DecryptRequest) => invoke<OperationResult>("decrypt_pdf", { request }),
    pdfToImages: (request: PdfToImageRequest) => invoke<OperationResult>("pdf_to_images", { request }),
};
