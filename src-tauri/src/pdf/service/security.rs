// AES-256 encryption and password removal.
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use lopdf::encryption::crypt_filters::{Aes256CryptFilter, CryptFilter};
use lopdf::{EncryptionState, EncryptionVersion, Permissions};

use crate::core::error::{AppError, AppResult};
use crate::pdf::model::dto::{DecryptRequest, EncryptRequest, OperationResult};
use crate::pdf::service::document_io::{load, save_compact, save_plain, strip_encryption, was_protected};

const CRYPT_FILTER_NAME: &[u8] = b"StdCF";
const FILE_KEY_LENGTH: usize = 32;

pub fn encrypt(request: &EncryptRequest) -> AppResult<OperationResult> {
    if request.user_password.is_empty() {
        return Err(AppError::InvalidArgument("open password must not be empty".into()));
    }
    let mut document = load(&request.source)?;
    strip_encryption(&mut document);

    // Without a separate owner password the open password also unlocks every permission.
    let owner_password = request
        .owner_password
        .as_deref()
        .filter(|password| !password.is_empty())
        .unwrap_or(&request.user_password);

    let mut file_key = [0u8; FILE_KEY_LENGTH];
    getrandom::fill(&mut file_key).map_err(|error| AppError::Task(error.to_string()))?;
    let crypt_filter: Arc<dyn CryptFilter> = Arc::new(Aes256CryptFilter);
    let version = EncryptionVersion::V5 {
        encrypt_metadata: true,
        crypt_filters: BTreeMap::from([(CRYPT_FILTER_NAME.to_vec(), crypt_filter)]),
        file_encryption_key: &file_key,
        stream_filter: CRYPT_FILTER_NAME.to_vec(),
        string_filter: CRYPT_FILTER_NAME.to_vec(),
        owner_password,
        user_password: &request.user_password,
        permissions: permissions(request),
    };
    let state = EncryptionState::try_from(version)?;
    document.compress();
    document.encrypt(&state)?;
    save_plain(&mut document, Path::new(&request.output_path))?;
    log::info!("encrypted {} into {}", request.source.path, request.output_path);
    Ok(OperationResult { output_paths: vec![request.output_path.clone()] })
}

pub fn decrypt(request: &DecryptRequest) -> AppResult<OperationResult> {
    let mut document = load(&request.source)?;
    if !was_protected(&document) {
        return Err(AppError::InvalidArgument("the document is not encrypted".into()));
    }
    strip_encryption(&mut document);
    save_compact(&mut document, Path::new(&request.output_path))?;
    log::info!("removed password from {} into {}", request.source.path, request.output_path);
    Ok(OperationResult { output_paths: vec![request.output_path.clone()] })
}

fn permissions(request: &EncryptRequest) -> Permissions {
    // Accessibility extraction must stay allowed (ISO 32000-2, 7.6.4.2).
    let mut permissions = Permissions::COPYABLE_FOR_ACCESSIBILITY;
    if request.allow_print {
        permissions |= Permissions::PRINTABLE | Permissions::PRINTABLE_IN_HIGH_QUALITY;
    }
    if request.allow_copy {
        permissions |= Permissions::COPYABLE;
    }
    if request.allow_modify {
        permissions |= Permissions::MODIFIABLE
            | Permissions::ANNOTABLE
            | Permissions::FILLABLE
            | Permissions::ASSEMBLABLE;
    }
    permissions
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pdf::model::dto::PdfSource;
    use crate::pdf::service::test_support::{page_labels, write_sample};
    use lopdf::Document;

    fn source(path: &Path, password: Option<&str>) -> PdfSource {
        PdfSource { path: path.to_string_lossy().into_owned(), password: password.map(str::to_owned) }
    }

    fn encrypt_request(input: &Path, output: &Path) -> EncryptRequest {
        EncryptRequest {
            source: source(input, None),
            user_password: "open-sesame".into(),
            owner_password: Some("owner".into()),
            allow_print: true,
            allow_copy: false,
            allow_modify: false,
            output_path: output.to_string_lossy().into_owned(),
        }
    }

    #[test]
    fn encrypted_file_needs_the_password() {
        let dir = tempfile::tempdir().unwrap();
        let (input, locked) = (dir.path().join("in.pdf"), dir.path().join("locked.pdf"));
        write_sample(&input, "P", 2);
        encrypt(&encrypt_request(&input, &locked)).unwrap();

        assert!(load(&source(&locked, None)).is_err());
        assert!(matches!(load(&source(&locked, Some("wrong"))), Err(AppError::InvalidPassword)));
        let opened = load(&source(&locked, Some("open-sesame"))).unwrap();
        assert_eq!(page_labels(&opened), vec!["P1", "P2"]);
    }

    #[test]
    fn decrypt_round_trip_removes_the_password() {
        let dir = tempfile::tempdir().unwrap();
        let (input, locked, unlocked) =
            (dir.path().join("in.pdf"), dir.path().join("locked.pdf"), dir.path().join("unlocked.pdf"));
        write_sample(&input, "P", 1);
        encrypt(&encrypt_request(&input, &locked)).unwrap();
        decrypt(&DecryptRequest {
            source: source(&locked, Some("open-sesame")),
            output_path: unlocked.to_string_lossy().into_owned(),
        })
        .unwrap();
        let document = Document::load(&unlocked).unwrap();
        assert!(!document.is_encrypted());
        assert_eq!(page_labels(&document), vec!["P1"]);
    }

    #[test]
    fn rejects_empty_password_and_plain_decrypt() {
        let dir = tempfile::tempdir().unwrap();
        let (input, output) = (dir.path().join("in.pdf"), dir.path().join("out.pdf"));
        write_sample(&input, "P", 1);
        let mut request = encrypt_request(&input, &output);
        request.user_password.clear();
        assert!(encrypt(&request).is_err());
        let plain = DecryptRequest { source: source(&input, None), output_path: request.output_path };
        assert!(decrypt(&plain).is_err());
    }
}
