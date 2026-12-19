// Builds a new document from pages picked out of one or more source documents.
// Merge, split and page editing are all expressed as a list of `PageRef`s.
use std::collections::{BTreeMap, HashMap, HashSet};

use lopdf::{dictionary, Dictionary, Document, Object, ObjectId};

use crate::core::error::{AppError, AppResult};
use crate::pdf::config::OUTPUT_PDF_VERSION;
use crate::pdf::service::acro_form;
use crate::pdf::service::named_dest::{pin_destination, NamedDestinations};
use crate::pdf::service::outline::{self, OutlineSource};

const RIGHT_ANGLE: i32 = 90;
const FULL_TURN: i32 = 360;

// Page attributes a page inherits from its ancestors in the page tree (ISO 32000-1, 7.7.3.4).
const INHERITABLE_KEYS: [&[u8]; 4] = [b"Resources", b"MediaBox", b"CropBox", b"Rotate"];

// Catalog entries taken over from the source of the first page. They describe the document as
// a whole and hold no reference to a page.
const CARRIED_CATALOG_KEYS: [&[u8]; 5] = [b"Lang", b"Metadata", b"PageLayout", b"PageMode", b"ViewerPreferences"];

// Entries a blank page copies from its neighbour, so that both are shown at the same size.
const BLANK_PAGE_KEYS: [&[u8]; 3] = [b"MediaBox", b"CropBox", b"Rotate"];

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
    let Some(first_page) = pages.first() else {
        return Err(AppError::InvalidArgument("no pages selected".into()));
    };

    let mut output = Document::with_version(OUTPUT_PDF_VERSION);
    let source_order = source_order(sources.len(), pages)?;
    let mut roots: HashMap<usize, SourceRoot> = HashMap::new();
    let mut structural_ids: Vec<ObjectId> = Vec::new();

    for &index in &source_order {
        let mut source = sources[index].clone();
        source.renumber_objects_with(output.max_id + 1);
        roots.insert(index, SourceRoot::read(&source));
        structural_ids.extend(structural_object_ids(&source));
        output.max_id = source.max_id;
        output.objects.extend(source.objects);
    }

    let pages_id = output.new_object_id();
    let mut kids = Vec::with_capacity(pages.len());
    let mut remapped: HashMap<ObjectId, ObjectId> = HashMap::new();
    let mut annotation_ids: HashSet<ObjectId> = HashSet::new();

    for page in pages {
        let root = &roots[&page.source_index];
        let old_id = *root
            .pages
            .get(&page.page_number)
            .ok_or_else(|| AppError::InvalidArgument(format!("page {} does not exist", page.page_number)))?;
        let mut dict = flatten_page(&output, old_id)?;
        let current = dict.get(b"Rotate").and_then(Object::as_i64).unwrap_or(0) as i32;
        let rotation = normalize_rotation(current + page.extra_rotation)?;
        dict.set("Rotate", rotation as i64);
        dict.set("Parent", pages_id);
        // The name trees of the sources are not kept, so links have to name their page directly.
        for annotation_id in page_annotation_ids(&output, &dict) {
            if annotation_ids.insert(annotation_id) {
                pin_destination(&mut output, annotation_id, &root.named);
            }
        }
        let new_id = output.add_object(dict);
        remapped.entry(old_id).or_insert(new_id);
        kids.push(Object::Reference(new_id));
    }

    let outline_sources: Vec<OutlineSource> = source_order
        .iter()
        .map(|index| OutlineSource { catalog: &roots[index].catalog, named: &roots[index].named })
        .collect();
    let outlines_id = outline::carry_over(&mut output, &outline_sources, &remapped);
    let catalogs: Vec<&Dictionary> = source_order.iter().map(|index| &roots[index].catalog).collect();
    let form_id = acro_form::carry_over(&mut output, &catalogs, &annotation_ids);

    // Drop the old page trees and catalogs so unselected pages do not stay reachable.
    for id in structural_ids {
        output.objects.remove(&id);
    }
    let removed_pages: HashSet<ObjectId> = roots
        .values()
        .flat_map(|root| root.pages.values().copied())
        .filter(|id| !remapped.contains_key(id))
        .collect();
    for object in output.objects.values_mut() {
        redirect_page_references(object, &remapped, &removed_pages);
    }

    let count = kids.len() as i64;
    output.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => count }),
    );

    let primary = &roots[&first_page.source_index];
    let mut catalog = dictionary! { "Type" => "Catalog", "Pages" => pages_id };
    for key in CARRIED_CATALOG_KEYS {
        if let Ok(value) = primary.catalog.get(key) {
            catalog.set(key.to_vec(), value.clone());
        }
    }
    if let Some(id) = outlines_id {
        catalog.set("Outlines", id);
    }
    if let Some(id) = form_id {
        catalog.set("AcroForm", id);
    }
    let catalog_id = output.add_object(catalog);
    output.trailer.set("Root", catalog_id);
    if let Some(info) = &primary.info {
        output.trailer.set("Info", info.clone());
    }

    output.prune_objects();
    output.renumber_objects();
    Ok(output)
}

// Inserts an empty page at `position` (0-based) of a composed document. It takes the size of
// the page before it, or of the page after it when it comes first.
pub fn insert_blank_page(document: &mut Document, position: usize) -> AppResult<()> {
    let pages_id = document.catalog()?.get(b"Pages")?.as_reference()?;
    let kids = document.get_dictionary(pages_id)?.get(b"Kids")?.as_array()?;
    let position = position.min(kids.len());
    let neighbour_id = kids
        .get(position.saturating_sub(1))
        .ok_or_else(|| AppError::InvalidArgument("a blank page needs a page next to it".into()))?
        .as_reference()?;
    let neighbour = document.get_dictionary(neighbour_id)?;

    let mut page = dictionary! { "Type" => "Page", "Parent" => pages_id, "Resources" => dictionary! {} };
    for key in BLANK_PAGE_KEYS {
        if let Ok(value) = neighbour.get(key) {
            page.set(key.to_vec(), value.clone());
        }
    }
    let page_id = document.add_object(page);

    let pages = document.get_dictionary_mut(pages_id)?;
    let kids = pages.get_mut(b"Kids")?.as_array_mut()?;
    kids.insert(position, page_id.into());
    let count = kids.len() as i64;
    pages.set("Count", count);
    Ok(())
}

// What a source contributes besides its page content, read after its objects were renumbered.
struct SourceRoot {
    pages: BTreeMap<u32, ObjectId>,
    catalog: Dictionary,
    // Title, author and the like, from the trailer.
    info: Option<Object>,
    named: NamedDestinations,
}

impl SourceRoot {
    fn read(source: &Document) -> Self {
        let catalog = source.catalog().cloned().unwrap_or_default();
        Self {
            pages: source.get_pages(),
            named: NamedDestinations::collect(source, &catalog),
            info: source.trailer.get(b"Info").ok().cloned(),
            catalog,
        }
    }
}

// Sources that contribute a page, in the order they first appear in the output.
fn source_order(source_count: usize, pages: &[PageRef]) -> AppResult<Vec<usize>> {
    let mut order: Vec<usize> = Vec::new();
    for page in pages {
        if page.source_index >= source_count {
            return Err(AppError::InvalidArgument(format!("source {} does not exist", page.source_index)));
        }
        if !order.contains(&page.source_index) {
            order.push(page.source_index);
        }
    }
    Ok(order)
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

fn page_annotation_ids(document: &Document, page: &Dictionary) -> Vec<ObjectId> {
    page.get_deref(b"Annots", document)
        .and_then(Object::as_array)
        .map(|annotations| annotations.iter().filter_map(|annotation| annotation.as_reference().ok()).collect())
        .unwrap_or_default()
}

// Copies a page dictionary and pulls inherited attributes down from its ancestors.
pub fn flatten_page(document: &Document, page_id: ObjectId) -> AppResult<Dictionary> {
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

// Points a reference to a kept page at its copy, and cuts a reference to a removed page so
// that nothing (a link, a bookmark, a form field) keeps the removed content in the saved file.
fn redirect_page_references(object: &mut Object, remapped: &HashMap<ObjectId, ObjectId>, removed: &HashSet<ObjectId>) {
    match object {
        Object::Reference(id) => {
            if let Some(new_id) = remapped.get(id) {
                *id = *new_id;
            } else if removed.contains(id) {
                *object = Object::Null;
            }
        }
        Object::Array(items) => items.iter_mut().for_each(|item| redirect_page_references(item, remapped, removed)),
        Object::Dictionary(dict) => dict.iter_mut().for_each(|(_, value)| redirect_page_references(value, remapped, removed)),
        Object::Stream(stream) => {
            stream.dict.iter_mut().for_each(|(_, value)| redirect_page_references(value, remapped, removed))
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pdf::service::test_support::{
        add_link, add_text_field, holds_bytes, page_id, page_labels, sample_document, set_title,
    };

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

    fn page(source_index: usize, page_number: u32) -> PageRef {
        PageRef { source_index, page_number, extra_rotation: 0 }
    }

    fn link_destination(document: &Document, page_number: u32) -> Vec<Object> {
        let page = document.get_dictionary(page_id(document, page_number)).unwrap();
        let annotation_id = page_annotation_ids(document, page)[0];
        document.get_dictionary(annotation_id).unwrap().get(b"Dest").unwrap().as_array().unwrap().clone()
    }

    #[test]
    fn keeps_the_document_info_of_the_first_source() {
        let (mut first, mut second) = (sample_document("A", 1), sample_document("B", 1));
        set_title(&mut first, "Alpha");
        set_title(&mut second, "Beta");
        let output = compose(&[&first, &second], &[page(1, 1), page(0, 1)]).unwrap();
        let info_id = output.trailer.get(b"Info").unwrap().as_reference().unwrap();
        assert_eq!(output.get_dictionary(info_id).unwrap().get(b"Title").unwrap().as_str().unwrap(), b"Beta");
    }

    #[test]
    fn keeps_viewer_settings_of_the_catalog() {
        let mut source = sample_document("A", 1);
        source.catalog_mut().unwrap().set("PageMode", "UseOutlines");
        let output = compose(&[&source], &[page(0, 1)]).unwrap();
        assert_eq!(output.catalog().unwrap().get(b"PageMode").unwrap().as_name().unwrap(), b"UseOutlines");
    }

    #[test]
    fn links_follow_the_copy_of_their_page() {
        let mut source = sample_document("A", 2);
        let target = page_id(&source, 2);
        add_link(&mut source, 1, vec![target.into(), "Fit".into()].into());
        let output = compose(&[&source], &[page(0, 2), page(0, 1)]).unwrap();
        let destination = link_destination(&output, 2);
        assert_eq!(destination[0].as_reference().unwrap(), page_id(&output, 1));
    }

    #[test]
    fn named_link_destinations_become_explicit() {
        let mut source = sample_document("A", 2);
        let target = page_id(&source, 2);
        let names = dictionary! { "Names" => vec![Object::string_literal("end"), vec![target.into(), "Fit".into()].into()] };
        source.catalog_mut().unwrap().set("Names", dictionary! { "Dests" => names });
        add_link(&mut source, 1, Object::string_literal("end"));
        let output = compose(&[&source], &[page(0, 1), page(0, 2)]).unwrap();
        assert_eq!(link_destination(&output, 1)[0].as_reference().unwrap(), page_id(&output, 2));
    }

    #[test]
    fn a_link_does_not_keep_a_removed_page_in_the_file() {
        let mut source = sample_document("A", 2);
        let target = page_id(&source, 2);
        add_link(&mut source, 1, vec![target.into(), "Fit".into()].into());
        assert!(holds_bytes(&source, b"A2"));

        let output = compose(&[&source], &[page(0, 1)]).unwrap();
        assert!(!holds_bytes(&output, b"A2"));
        assert!(link_destination(&output, 1)[0].is_null());
    }

    #[test]
    fn keeps_the_form_of_a_source() {
        let mut source = sample_document("A", 2);
        add_text_field(&mut source, 1, "name");
        add_text_field(&mut source, 2, "address");
        let output = compose(&[&source], &[page(0, 2)]).unwrap();
        let catalog = output.catalog().unwrap();
        let form = output.get_dict_in_dict(catalog, b"AcroForm").unwrap();
        let fields = form.get(b"Fields").unwrap().as_array().unwrap();
        assert_eq!(fields.len(), 1);
        let field = output.get_dictionary(fields[0].as_reference().unwrap()).unwrap();
        assert_eq!(field.get(b"T").unwrap().as_str().unwrap(), b"address");
        assert_eq!(field.get(b"P").unwrap().as_reference().unwrap(), page_id(&output, 1));
    }

    #[test]
    fn merged_forms_with_the_same_field_name_stay_apart() {
        let (mut first, mut second) = (sample_document("A", 1), sample_document("B", 1));
        add_text_field(&mut first, 1, "name");
        add_text_field(&mut second, 1, "name");
        let output = compose(&[&first, &second], &[page(0, 1), page(1, 1)]).unwrap();
        let catalog = output.catalog().unwrap();
        let form = output.get_dict_in_dict(catalog, b"AcroForm").unwrap();
        let fields: Vec<&Dictionary> = form
            .get(b"Fields")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .map(|field| output.get_dictionary(field.as_reference().unwrap()).unwrap())
            .collect();
        assert_eq!(fields[0].get(b"T").unwrap().as_str().unwrap(), b"name");
        assert_eq!(fields[1].get(b"T").unwrap().as_str().unwrap(), b"form1");
        let wrapped_id = fields[1].get(b"Kids").unwrap().as_array().unwrap()[0].as_reference().unwrap();
        let wrapped = output.get_dictionary(wrapped_id).unwrap();
        assert_eq!(wrapped.get(b"T").unwrap().as_str().unwrap(), b"name");
        assert_eq!(wrapped.get(b"Parent").unwrap().as_reference().unwrap(), form.get(b"Fields").unwrap().as_array().unwrap()[1].as_reference().unwrap());
    }

    #[test]
    fn inserts_blank_pages_sized_like_their_neighbour() {
        let source = sample_document("A", 2);
        let mut output = compose(&[&source], &[page(0, 1), PageRef { source_index: 0, page_number: 2, extra_rotation: 90 }]).unwrap();
        // One in front, one in the middle and one at the end of the final order.
        insert_blank_page(&mut output, 0).unwrap();
        insert_blank_page(&mut output, 2).unwrap();
        insert_blank_page(&mut output, 4).unwrap();

        assert_eq!(page_labels(&output), vec!["", "A1", "", "A2", ""]);
        let rotations: Vec<i64> = (1..=5)
            .map(|number| {
                let dict = output.get_dictionary(page_id(&output, number)).unwrap();
                assert!(dict.has(b"MediaBox"));
                dict.get(b"Rotate").unwrap().as_i64().unwrap()
            })
            .collect();
        assert_eq!(rotations, vec![0, 0, 0, 90, 90]);
        let pages_id = output.catalog().unwrap().get(b"Pages").unwrap().as_reference().unwrap();
        assert_eq!(output.get_dictionary(pages_id).unwrap().get(b"Count").unwrap().as_i64().unwrap(), 5);
    }
}
