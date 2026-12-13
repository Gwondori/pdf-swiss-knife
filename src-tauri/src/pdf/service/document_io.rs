// Loading and saving lopdf documents, shared by every PDF service.
use std::path::Path;

use lopdf::{Document, Object, SaveOptions};

use crate::core::error::AppResult;
use crate::pdf::model::dto::PdfSource;

// Loads a document and decrypts it with the given password (empty when none).
pub fn load(source: &PdfSource) -> AppResult<Document> {
    let password = source.password.as_deref().unwrap_or_default();
    let document = Document::load_with_password(&source.path, password)?;
    Ok(document)
}

// True when the file on disk was encrypted, whether or not it has been decrypted in memory.
pub fn was_protected(document: &Document) -> bool {
    document.is_encrypted() || document.was_encrypted()
}

// Drops the /Encrypt entry of a document that was decrypted while loading, so it saves in the clear.
pub fn strip_encryption(document: &mut Document) {
    if let Ok(Object::Reference(id)) = document.trailer.get(b"Encrypt").cloned() {
        document.objects.remove(&id);
    }
    document.trailer.remove(b"Encrypt");
    document.encryption_state = None;
}

// Saves with object and cross-reference streams for a compact, modern file.
pub fn save_compact(document: &mut Document, path: &Path) -> AppResult<()> {
    let options = SaveOptions::builder().use_object_streams(true).use_xref_streams(true).build();
    let mut file = std::io::BufWriter::new(std::fs::File::create(path)?);
    document.save_with_options(&mut file, options)?;
    Ok(())
}

// Saves with a classic layout. Encrypted documents must use this.
pub fn save_plain(document: &mut Document, path: &Path) -> AppResult<()> {
    document.save(path)?;
    Ok(())
}
