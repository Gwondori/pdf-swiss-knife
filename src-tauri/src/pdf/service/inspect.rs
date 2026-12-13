// Basic information about a PDF before the user picks an operation.
use std::path::Path;

use crate::core::error::{AppError, AppResult};
use crate::core::fs_util::file_size;
use crate::pdf::model::dto::{PdfInfo, PdfSource};
use crate::pdf::service::document_io::{load, was_protected};

pub fn pdf_info(source: &PdfSource) -> AppResult<PdfInfo> {
    let file_size = file_size(Path::new(&source.path))?;
    match load(source) {
        Ok(document) => Ok(PdfInfo {
            page_count: document.get_pages().len() as u32,
            encrypted: was_protected(&document),
            needs_password: false,
            file_size,
        }),
        Err(AppError::InvalidPassword) => Ok(PdfInfo { page_count: 0, encrypted: true, needs_password: true, file_size }),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pdf::model::dto::EncryptRequest;
    use crate::pdf::service::security::encrypt;
    use crate::pdf::service::test_support::write_sample;

    #[test]
    fn reports_page_count_and_password_need() {
        let dir = tempfile::tempdir().unwrap();
        let (plain, locked) = (dir.path().join("plain.pdf"), dir.path().join("locked.pdf"));
        write_sample(&plain, "P", 4);
        let plain_source = PdfSource { path: plain.to_string_lossy().into_owned(), password: None };
        let info = pdf_info(&plain_source).unwrap();
        assert_eq!((info.page_count, info.encrypted, info.needs_password), (4, false, false));

        encrypt(&EncryptRequest {
            source: plain_source,
            user_password: "pw".into(),
            owner_password: None,
            allow_print: true,
            allow_copy: true,
            allow_modify: true,
            output_path: locked.to_string_lossy().into_owned(),
        })
        .unwrap();
        let mut locked_source = PdfSource { path: locked.to_string_lossy().into_owned(), password: None };
        assert!(pdf_info(&locked_source).unwrap().needs_password);
        locked_source.password = Some("pw".into());
        let unlocked = pdf_info(&locked_source).unwrap();
        assert_eq!((unlocked.page_count, unlocked.encrypted), (4, true));
    }
}
