// Merge, split and page editing, all built on the page composer.
use std::ops::RangeInclusive;
use std::path::Path;

use lopdf::Document;

use crate::core::error::{AppError, AppResult};
use crate::core::fs_util::{file_stem_or, index_width, require_dir, unique_path};
use crate::pdf::config::PDF_EXTENSION;
use crate::pdf::model::dto::{MergeRequest, OperationResult, PageEditRequest, PageOperation, SplitMode, SplitRequest};
use crate::pdf::service::document_io::{load, save_compact};
use crate::pdf::service::page_composer::{compose, insert_blank_page, PageRef};
use crate::pdf::service::page_range::{chunk, parse_groups};

const DEFAULT_STEM: &str = "document";

pub fn merge(request: &MergeRequest) -> AppResult<OperationResult> {
    if request.sources.len() < 2 {
        return Err(AppError::InvalidArgument("merge needs at least two files".into()));
    }
    let documents: Vec<Document> = request.sources.iter().map(load).collect::<AppResult<_>>()?;
    let pages: Vec<PageRef> = documents
        .iter()
        .enumerate()
        .flat_map(|(source_index, document)| {
            document.get_pages().into_keys().map(move |page_number| PageRef {
                source_index,
                page_number,
                extra_rotation: 0,
            })
        })
        .collect();
    let references: Vec<&Document> = documents.iter().collect();
    let mut output = compose(&references, &pages)?;
    let output_path = Path::new(&request.output_path);
    save_compact(&mut output, output_path)?;
    log::info!("merged {} files ({} pages) into {}", documents.len(), pages.len(), output_path.display());
    Ok(OperationResult { output_paths: vec![request.output_path.clone()] })
}

pub fn split(request: &SplitRequest) -> AppResult<OperationResult> {
    let output_dir = Path::new(&request.output_dir);
    require_dir(output_dir)?;
    let document = load(&request.source)?;
    let page_count = document.get_pages().len() as u32;
    let groups = split_groups(&request.mode, page_count)?;
    let stem = file_stem_or(Path::new(&request.source.path), DEFAULT_STEM);
    let width = index_width(groups.len());

    let mut output_paths = Vec::with_capacity(groups.len());
    for (index, group) in groups.into_iter().enumerate() {
        let pages: Vec<PageRef> = group
            .map(|page_number| PageRef { source_index: 0, page_number, extra_rotation: 0 })
            .collect();
        let mut output = compose(&[&document], &pages)?;
        let name = format!("{stem}_{:0width$}", index + 1);
        let path = unique_path(output_dir, &name, PDF_EXTENSION);
        save_compact(&mut output, &path)?;
        output_paths.push(path.to_string_lossy().into_owned());
    }
    log::info!("split {} into {} files", request.source.path, output_paths.len());
    Ok(OperationResult { output_paths })
}

// Builds one document from pages of one or more sources, in the order given. Blank pages are
// added after the source pages are in place, since they take their size from a neighbour.
pub fn edit_pages(request: &PageEditRequest) -> AppResult<OperationResult> {
    let documents: Vec<Document> = request.sources.iter().map(load).collect::<AppResult<_>>()?;
    let references: Vec<&Document> = documents.iter().collect();

    let mut pages: Vec<PageRef> = Vec::new();
    let mut blank_positions: Vec<usize> = Vec::new();
    for (position, operation) in request.pages.iter().enumerate() {
        match *operation {
            PageOperation::Source { source, page, rotation } => {
                pages.push(PageRef { source_index: source, page_number: page, extra_rotation: rotation })
            }
            PageOperation::Blank => blank_positions.push(position),
        }
    }
    let mut output = compose(&references, &pages)?;
    // Ascending positions refer to the final order, so each insert lands where it was asked for.
    for position in blank_positions {
        insert_blank_page(&mut output, position)?;
    }

    let output_path = Path::new(&request.output_path);
    save_compact(&mut output, output_path)?;
    log::info!("edited {} pages from {} files into {}", request.pages.len(), documents.len(), output_path.display());
    Ok(OperationResult { output_paths: vec![request.output_path.clone()] })
}

fn split_groups(mode: &SplitMode, page_count: u32) -> AppResult<Vec<RangeInclusive<u32>>> {
    match mode {
        SplitMode::EachPage => chunk(page_count, 1),
        SplitMode::EveryN { count } => chunk(page_count, *count),
        SplitMode::Ranges { ranges } => parse_groups(ranges, page_count),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pdf::model::dto::PdfSource;
    use crate::pdf::service::test_support::{page_labels, write_sample};

    fn source(path: &Path) -> PdfSource {
        PdfSource { path: path.to_string_lossy().into_owned(), password: None }
    }

    #[test]
    fn merges_two_files() {
        let dir = tempfile::tempdir().unwrap();
        let (a, b, out) = (dir.path().join("a.pdf"), dir.path().join("b.pdf"), dir.path().join("out.pdf"));
        write_sample(&a, "A", 2);
        write_sample(&b, "B", 2);
        let request = MergeRequest {
            sources: vec![source(&a), source(&b)],
            output_path: out.to_string_lossy().into_owned(),
        };
        merge(&request).unwrap();
        assert_eq!(page_labels(&Document::load(&out).unwrap()), vec!["A1", "A2", "B1", "B2"]);
    }

    #[test]
    fn merge_rejects_single_file() {
        let request = MergeRequest { sources: vec![source(Path::new("a.pdf"))], output_path: "o.pdf".into() };
        assert!(merge(&request).is_err());
    }

    #[test]
    fn splits_by_ranges_into_numbered_files() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("book.pdf");
        write_sample(&input, "P", 5);
        let out_dir = dir.path().join("out");
        std::fs::create_dir(&out_dir).unwrap();
        let request = SplitRequest {
            source: source(&input),
            mode: SplitMode::Ranges { ranges: "1-2, 4-".into() },
            output_dir: out_dir.to_string_lossy().into_owned(),
        };
        let result = split(&request).unwrap();
        assert_eq!(result.output_paths.len(), 2);
        assert!(result.output_paths[0].ends_with("book_1.pdf"));
        assert_eq!(page_labels(&Document::load(&result.output_paths[1]).unwrap()), vec!["P4", "P5"]);
    }

    #[test]
    fn splits_every_n_pages() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("in.pdf");
        write_sample(&input, "P", 5);
        let request = SplitRequest {
            source: source(&input),
            mode: SplitMode::EveryN { count: 2 },
            output_dir: dir.path().to_string_lossy().into_owned(),
        };
        assert_eq!(split(&request).unwrap().output_paths.len(), 3);
    }

    fn source_page(source: usize, page: u32, rotation: i32) -> PageOperation {
        PageOperation::Source { source, page, rotation }
    }

    #[test]
    fn edits_order_rotation_and_deletion() {
        let dir = tempfile::tempdir().unwrap();
        let (input, out) = (dir.path().join("in.pdf"), dir.path().join("out.pdf"));
        write_sample(&input, "P", 3);
        let request = PageEditRequest {
            sources: vec![source(&input)],
            pages: vec![source_page(0, 3, 90), source_page(0, 2, 0)],
            output_path: out.to_string_lossy().into_owned(),
        };
        edit_pages(&request).unwrap();
        let document = Document::load(&out).unwrap();
        assert_eq!(page_labels(&document), vec!["P3", "P2"]);
        let first = document.get_dictionary(*document.get_pages().get(&1).unwrap()).unwrap();
        assert_eq!(first.get(b"Rotate").unwrap().as_i64().unwrap(), 90);
    }

    #[test]
    fn mixes_pages_of_several_files_with_blank_pages() {
        let dir = tempfile::tempdir().unwrap();
        let (front, back, out) = (dir.path().join("front.pdf"), dir.path().join("back.pdf"), dir.path().join("out.pdf"));
        write_sample(&front, "F", 2);
        write_sample(&back, "B", 2);
        let request = PageEditRequest {
            sources: vec![source(&front), source(&back)],
            pages: vec![
                source_page(0, 1, 0),
                source_page(1, 2, 0),
                PageOperation::Blank,
                source_page(0, 2, 0),
                source_page(1, 1, 0),
                PageOperation::Blank,
            ],
            output_path: out.to_string_lossy().into_owned(),
        };
        edit_pages(&request).unwrap();
        assert_eq!(page_labels(&Document::load(&out).unwrap()), vec!["F1", "B2", "", "F2", "B1", ""]);
    }

    #[test]
    fn a_file_whose_pages_were_all_removed_is_left_out() {
        let dir = tempfile::tempdir().unwrap();
        let (kept, unused, out) = (dir.path().join("kept.pdf"), dir.path().join("unused.pdf"), dir.path().join("out.pdf"));
        write_sample(&kept, "K", 1);
        write_sample(&unused, "U", 1);
        let request = PageEditRequest {
            sources: vec![source(&unused), source(&kept)],
            pages: vec![source_page(1, 1, 0)],
            output_path: out.to_string_lossy().into_owned(),
        };
        edit_pages(&request).unwrap();
        assert_eq!(page_labels(&Document::load(&out).unwrap()), vec!["K1"]);
    }

    #[test]
    fn rejects_blank_pages_only_and_unknown_sources() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("in.pdf");
        write_sample(&input, "P", 1);
        let output_path = dir.path().join("out.pdf").to_string_lossy().into_owned();
        let blank_only = PageEditRequest { sources: vec![source(&input)], pages: vec![PageOperation::Blank], output_path: output_path.clone() };
        assert!(edit_pages(&blank_only).is_err());
        let unknown = PageEditRequest { sources: vec![source(&input)], pages: vec![source_page(1, 1, 0)], output_path };
        assert!(edit_pages(&unknown).is_err());
    }
}
