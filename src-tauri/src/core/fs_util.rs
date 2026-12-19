use std::path::{Path, PathBuf};

use crate::core::error::{AppError, AppResult};

// Returns the file name without its extension, or the fallback when the path has none.
pub fn file_stem_or(path: &Path, fallback: &str) -> String {
    path.file_stem()
        .and_then(|stem| stem.to_str())
        .map(str::to_owned)
        .unwrap_or_else(|| fallback.to_owned())
}

// Builds `<dir>/<stem>.<ext>`, appending `_<n>` until the path does not exist yet.
pub fn unique_path(dir: &Path, stem: &str, extension: &str) -> PathBuf {
    let candidate = dir.join(format!("{stem}.{extension}"));
    if !candidate.exists() {
        return candidate;
    }
    (1..)
        .map(|index| dir.join(format!("{stem}_{index}.{extension}")))
        .find(|path| !path.exists())
        .expect("an unbounded range always yields a free path")
}

// Fails unless the directory exists, so a typo does not silently create folders.
pub fn require_dir(dir: &Path) -> AppResult<()> {
    if dir.is_dir() {
        Ok(())
    } else {
        Err(AppError::InvalidArgument(format!("not a directory: {}", dir.display())))
    }
}

// Picks a free `<dir>/<stem>.<ext>` for an output whose name the user did not type. The stem
// has to be a plain file name, so the result always stays inside the directory.
pub fn free_output_path(dir: &Path, stem: &str, extension: &str) -> AppResult<PathBuf> {
    require_dir(dir)?;
    if Path::new(stem).file_name().and_then(|name| name.to_str()) != Some(stem) {
        return Err(AppError::InvalidArgument(format!("not a file name: {stem}")));
    }
    Ok(unique_path(dir, stem, extension))
}

// Number of digits needed to print `count`, used to zero-pad output file indexes.
pub fn index_width(count: usize) -> usize {
    count.max(1).to_string().len()
}

pub fn file_size(path: &Path) -> AppResult<u64> {
    Ok(std::fs::metadata(path)?.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unique_path_appends_suffix_on_collision() {
        let dir = tempfile::tempdir().unwrap();
        let first = unique_path(dir.path(), "scan", "pdf");
        assert_eq!(first, dir.path().join("scan.pdf"));
        std::fs::write(&first, b"x").unwrap();
        assert_eq!(unique_path(dir.path(), "scan", "pdf"), dir.path().join("scan_1.pdf"));
    }

    #[test]
    fn stem_falls_back_when_missing() {
        assert_eq!(file_stem_or(Path::new("/tmp/a.png"), "img"), "a");
        assert_eq!(file_stem_or(Path::new("/"), "img"), "img");
    }

    #[test]
    fn index_width_counts_digits() {
        assert_eq!(index_width(0), 1);
        assert_eq!(index_width(9), 1);
        assert_eq!(index_width(10), 2);
        assert_eq!(index_width(250), 3);
    }

    #[test]
    fn free_output_path_stays_inside_the_directory() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(free_output_path(dir.path(), "a_locked", "pdf").unwrap(), dir.path().join("a_locked.pdf"));
        assert!(free_output_path(dir.path(), "../escape", "pdf").is_err());
        assert!(free_output_path(dir.path(), "sub/name", "pdf").is_err());
        assert!(free_output_path(&dir.path().join("missing"), "a", "pdf").is_err());
    }

    #[test]
    fn require_dir_rejects_missing_dir() {
        assert!(require_dir(Path::new("/definitely/not/here")).is_err());
    }
}
