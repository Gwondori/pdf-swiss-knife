// Builds a new document from pages picked out of one or more source documents.
// Merge, split and page editing are all expressed as a list of `PageRef`s.
use std::collections::{BTreeMap, HashMap};

use lopdf::{dictionary, Dictionary, Document, Object, ObjectId};

use crate::core::error::{AppError, AppResult};
use crate::pdf::config::OUTPUT_PDF_VERSION;

const RIGHT_ANGLE: i32 = 90;
const FULL_TURN: i32 = 360;

// Page attributes a page inherits from its ancestors in the page tree (ISO 32000-1, 7.7.3.4).
const INHERITABLE_KEYS: [&[u8]; 4] = [b"Resources", b"MediaBox", b"CropBox", b"Rotate"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageRef {
    pub source_index: usize,
    // 1-based page number in the source.
    pub page_number: u32,
    // Clockwise degrees added to the page's own rotation.
    pub extra_rotation: i32,
}

// Normalizes clockwise degrees to 0, 90, 180 or 270. Anything else is rejected.
pub fn normalize_rotation(degrees: i32) -> AppResult<i32> {
    if degrees % RIGHT_ANGLE != 0 {
        return Err(AppError::InvalidArgument(format!("rotation {degrees} is not a multiple of 90")));
    }
    Ok(degrees.rem_euclid(FULL_TURN))
}

pub fn compose(sources: &[&Document], pages: &[PageRef]) -> AppResult<Document> {
    if pages.is_empty() {
        return Err(AppError::InvalidArgument("no pages selected".into()));
    }

    let mut output = Document::with_version(OUTPUT_PDF_VERSION);
    let used_sources = used_source_indexes(sources.len(), pages)?;
    let mut page_maps: HashMap<usize, BTreeMap<u32, ObjectId>> = HashMap::new();
    let mut structural_ids: Vec<ObjectId> = Vec::new();

    for index in used_sources {
        let mut source = sources[index].clone();
        source.renumber_objects_with(output.max_id + 1);
        page_maps.insert(index, source.get_pages());
        structural_ids.extend(structural_object_ids(&source));
        output.max_id = source.max_id;
        output.objects.extend(source.objects);
    }

    let pages_id = output.new_object_id();
    let mut kids = Vec::with_capacity(pages.len());
    let mut remapped: HashMap<ObjectId, ObjectId> = HashMap::new();

    for page in pages {
        let old_id = *page_maps
            .get(&page.source_index)
            .and_then(|map| map.get(&page.page_number))
            .ok_or_else(|| AppError::InvalidArgument(format!("page {} does not exist", page.page_number)))?;
        let mut dict = flatten_page(&output, old_id)?;
        let current = dict.get(b"Rotate").and_then(Object::as_i64).unwrap_or(0) as i32;
        let rotation = normalize_rotation(current + page.extra_rotation)?;
        dict.set("Rotate", rotation as i64);
        dict.set("Parent", pages_id);
        let new_id = output.add_object(dict);
        remapped.entry(old_id).or_insert(new_id);
        kids.push(Object::Reference(new_id));
    }

    // Drop the old page trees and catalogs so unselected pages do not stay reachable.
    for id in structural_ids {
        output.objects.remove(&id);
    }
    // Links and annotations that pointed at an old page object now point at its copy.
    for object in output.objects.values_mut() {
        remap_references(object, &remapped);
    }

    let count = kids.len() as i64;
    output.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => count }),
    );
    let catalog_id = output.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
    output.trailer.set("Root", catalog_id);

    output.prune_objects();
    output.renumber_objects();
    Ok(output)
}

fn used_source_indexes(source_count: usize, pages: &[PageRef]) -> AppResult<Vec<usize>> {
    let mut used: Vec<usize> = pages.iter().map(|page| page.source_index).collect();
    used.sort_unstable();
    used.dedup();
    if let Some(&index) = used.iter().find(|&&index| index >= source_count) {
        return Err(AppError::InvalidArgument(format!("source {index} does not exist")));
    }
    Ok(used)
}

fn structural_object_ids(document: &Document) -> Vec<ObjectId> {
    document
        .objects
        .iter()
        .filter(|(_, object)| {
            object
                .as_dict()
                .map(|dict| dict.has_type(b"Pages") || dict.has_type(b"Catalog"))
                .unwrap_or(false)
        })
        .map(|(id, _)| *id)
        .collect()
}

// Copies a page dictionary and pulls inherited attributes down from its ancestors.
fn flatten_page(document: &Document, page_id: ObjectId) -> AppResult<Dictionary> {
    let mut dict = document.get_dictionary(page_id)?.clone();
    let mut parent = dict.get(b"Parent").and_then(Object::as_reference).ok();
    let mut visited = vec![page_id];
    while let Some(parent_id) = parent {
        if visited.contains(&parent_id) {
            break;
        }
        visited.push(parent_id);
        let Ok(parent_dict) = document.get_dictionary(parent_id) else {
            break;
        };
        for key in INHERITABLE_KEYS {
            if !dict.has(key) {
                if let Ok(value) = parent_dict.get(key) {
                    dict.set(key.to_vec(), value.clone());
                }
            }
        }
        parent = parent_dict.get(b"Parent").and_then(Object::as_reference).ok();
    }
    Ok(dict)
}

fn remap_references(object: &mut Object, remapped: &HashMap<ObjectId, ObjectId>) {
    match object {
        Object::Reference(id) => {
            if let Some(new_id) = remapped.get(id) {
                *id = *new_id;
            }
        }
        Object::Array(items) => items.iter_mut().for_each(|item| remap_references(item, remapped)),
        Object::Dictionary(dict) => dict.iter_mut().for_each(|(_, value)| remap_references(value, remapped)),
        Object::Stream(stream) => stream.dict.iter_mut().for_each(|(_, value)| remap_references(value, remapped)),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pdf::service::test_support::{page_labels, sample_document};

    #[test]
    fn normalizes_rotation() {
        assert_eq!(normalize_rotation(-90).unwrap(), 270);
        assert_eq!(normalize_rotation(450).unwrap(), 90);
        assert!(normalize_rotation(45).is_err());
    }

    #[test]
    fn reorders_and_deletes_pages() {
        let source = sample_document("A", 3);
        let pages = [
            PageRef { source_index: 0, page_number: 3, extra_rotation: 0 },
            PageRef { source_index: 0, page_number: 1, extra_rotation: 0 },
        ];
        let output = compose(&[&source], &pages).unwrap();
        assert_eq!(page_labels(&output), vec!["A3", "A1"]);
    }

    #[test]
    fn merges_sources_in_order() {
        let first = sample_document("A", 2);
        let second = sample_document("B", 1);
        let pages = [
            PageRef { source_index: 0, page_number: 1, extra_rotation: 0 },
            PageRef { source_index: 0, page_number: 2, extra_rotation: 0 },
            PageRef { source_index: 1, page_number: 1, extra_rotation: 0 },
        ];
        let output = compose(&[&first, &second], &pages).unwrap();
        assert_eq!(page_labels(&output), vec!["A1", "A2", "B1"]);
    }

    #[test]
    fn adds_rotation_and_inherits_media_box() {
        let source = sample_document("A", 1);
        let pages = [PageRef { source_index: 0, page_number: 1, extra_rotation: -90 }];
        let output = compose(&[&source], &pages).unwrap();
        let page_id = *output.get_pages().get(&1).unwrap();
        let page = output.get_dictionary(page_id).unwrap();
        assert_eq!(page.get(b"Rotate").unwrap().as_i64().unwrap(), 270);
        assert!(page.has(b"MediaBox"));
    }

    #[test]
    fn duplicates_a_page_when_listed_twice() {
        let source = sample_document("A", 1);
        let page = PageRef { source_index: 0, page_number: 1, extra_rotation: 0 };
        let output = compose(&[&source], &[page, page]).unwrap();
        assert_eq!(page_labels(&output), vec!["A1", "A1"]);
    }

    #[test]
    fn rejects_missing_page_and_empty_selection() {
        let source = sample_document("A", 1);
        let missing = [PageRef { source_index: 0, page_number: 2, extra_rotation: 0 }];
        assert!(compose(&[&source], &missing).is_err());
        assert!(compose(&[&source], &[]).is_err());
    }
}
