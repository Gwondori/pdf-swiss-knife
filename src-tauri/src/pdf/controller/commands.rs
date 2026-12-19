// Tauri IPC boundary. Every command runs its work on the blocking pool so the UI stays responsive.
use std::path::PathBuf;

use crate::core::error::{AppError, AppResult};
use crate::core::fs_util::free_output_path;
use crate::pdf::model::dto::{
    CompressRequest, CompressResult, DecryptRequest, EncryptRequest, ImageToPdfRequest, MergeRequest,
    OperationResult, PageEditRequest, PageNumberRequest, PageThumbnail, PageThumbnailRequest, PdfInfo, PdfSource,
    PdfToImageRequest, SplitRequest, WatermarkRequest,
};
use crate::pdf::service::{compress, image_to_pdf, inspect, organize, render, security, stamp, thumbnail};

async fn run_blocking<T, F>(name: &'static str, task: F) -> AppResult<T>
where
    T: Send + 'static,
    F: FnOnce() -> AppResult<T> + Send + 'static,
{
    log::debug!("{name} started");
    let result = tauri::async_runtime::spawn_blocking(task)
        .await
        .map_err(|error| AppError::Task(error.to_string()))
        .and_then(|result| result);
    if let Err(error) = &result {
        log::error!("{name} failed: {error}");
    }
    result
}

// Name for an output written into a folder, as batch runs do. Never names an existing file.
#[tauri::command]
pub async fn unique_output_path(directory: String, stem: String, extension: String) -> AppResult<String> {
    run_blocking("unique_output_path", move || {
        let path = free_output_path(&PathBuf::from(directory), &stem, &extension)?;
        Ok(path.to_string_lossy().into_owned())
    })
    .await
}

#[tauri::command]
pub async fn get_pdf_info(source: PdfSource) -> AppResult<PdfInfo> {
    run_blocking("get_pdf_info", move || inspect::pdf_info(&source)).await
}

#[tauri::command]
pub async fn get_page_thumbnails(request: PageThumbnailRequest) -> AppResult<Vec<PageThumbnail>> {
    run_blocking("get_page_thumbnails", move || thumbnail::page_thumbnails(&request)).await
}

#[tauri::command]
pub async fn get_image_thumbnail(path: String, max_width: u32) -> AppResult<String> {
    run_blocking("get_image_thumbnail", move || thumbnail::image_thumbnail(&PathBuf::from(path), max_width)).await
}

#[tauri::command]
pub async fn images_to_pdf(request: ImageToPdfRequest) -> AppResult<OperationResult> {
    run_blocking("images_to_pdf", move || image_to_pdf::convert(&request)).await
}

#[tauri::command]
pub async fn merge_pdfs(request: MergeRequest) -> AppResult<OperationResult> {
    run_blocking("merge_pdfs", move || organize::merge(&request)).await
}

#[tauri::command]
pub async fn split_pdf(request: SplitRequest) -> AppResult<OperationResult> {
    run_blocking("split_pdf", move || organize::split(&request)).await
}

#[tauri::command]
pub async fn edit_pages(request: PageEditRequest) -> AppResult<OperationResult> {
    run_blocking("edit_pages", move || organize::edit_pages(&request)).await
}

#[tauri::command]
pub async fn add_watermark(request: WatermarkRequest) -> AppResult<OperationResult> {
    run_blocking("add_watermark", move || stamp::add_watermark(&request)).await
}

#[tauri::command]
pub async fn add_page_numbers(request: PageNumberRequest) -> AppResult<OperationResult> {
    run_blocking("add_page_numbers", move || stamp::add_page_numbers(&request)).await
}

#[tauri::command]
pub async fn compress_pdf(request: CompressRequest) -> AppResult<CompressResult> {
    run_blocking("compress_pdf", move || compress::compress(&request)).await
}

#[tauri::command]
pub async fn encrypt_pdf(request: EncryptRequest) -> AppResult<OperationResult> {
    run_blocking("encrypt_pdf", move || security::encrypt(&request)).await
}

#[tauri::command]
pub async fn decrypt_pdf(request: DecryptRequest) -> AppResult<OperationResult> {
    run_blocking("decrypt_pdf", move || security::decrypt(&request)).await
}

#[tauri::command]
pub async fn pdf_to_images(request: PdfToImageRequest) -> AppResult<OperationResult> {
    run_blocking("pdf_to_images", move || render::pdf_to_images(&request)).await
}
