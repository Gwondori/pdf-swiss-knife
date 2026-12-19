// Carries bookmarks into a composed document. Items that lead to a removed page are dropped
// and the rest are relinked under one new outline root.
use std::collections::{HashMap, HashSet};

use lopdf::{dictionary, Dictionary, Document, Object, ObjectId};

use crate::pdf::config::MAX_OUTLINE_DEPTH;
use crate::pdf::service::named_dest::{clear_destination, pin_destination, NamedDestinations};

// Entry that ties an item to the logical structure tree, which is not carried over.
const STRUCTURE_ELEMENT_KEY: &[u8] = b"SE";

pub struct OutlineSource<'a> {
    pub catalog: &'a Dictionary,
    pub named: &'a NamedDestinations,
}

struct Item {
    id: ObjectId,
    // An open item shows its children when the document is opened.
    open: bool,
    children: Vec<Item>,
}

// Builds the outline of the composed document from the outlines of its sources, in source
// order. `kept_pages` maps each page that survives to its copy. Returns the new outline root.
pub fn carry_over(document: &mut Document, sources: &[OutlineSource], kept_pages: &HashMap<ObjectId, ObjectId>) -> Option<ObjectId> {
    let mut visited = HashSet::new();
    let mut items = Vec::new();
    for source in sources {
        let first = document
            .get_dict_in_dict(source.catalog, b"Outlines")
            .ok()
            .and_then(|root| reference(root, b"First"));
        let level = read_level(document, first, &mut visited, 0);
        items.extend(prune(document, level, source.named, kept_pages));
    }
    let (first, last) = (items.first()?.id, items.last()?.id);

    let root_id = document.new_object_id();
    link(document, &items, root_id);
    let count: i64 = items.iter().map(visible_count).sum();
    let root = dictionary! { "Type" => "Outlines", "First" => first, "Last" => last, "Count" => count };
    document.objects.insert(root_id, Object::Dictionary(root));
    Some(root_id)
}

// Reads one sibling chain and everything below it. `visited` stops a chain that loops.
fn read_level(document: &Document, first: Option<ObjectId>, visited: &mut HashSet<ObjectId>, depth: usize) -> Vec<Item> {
    let mut items = Vec::new();
    let mut current = first;
    while let Some(id) = current {
        if !visited.insert(id) {
            break;
        }
        let Ok(dict) = document.get_dictionary(id) else {
            break;
        };
        let children = if depth < MAX_OUTLINE_DEPTH {
            read_level(document, reference(dict, b"First"), visited, depth + 1)
        } else {
            Vec::new()
        };
        let open = dict.get(b"Count").and_then(Object::as_i64).map(|count| count > 0).unwrap_or(false);
        current = reference(dict, b"Next");
        items.push(Item { id, open, children });
    }
    items
}

fn prune(document: &mut Document, items: Vec<Item>, named: &NamedDestinations, kept_pages: &HashMap<ObjectId, ObjectId>) -> Vec<Item> {
    let mut kept = Vec::with_capacity(items.len());
    for mut item in items {
        let had_children = !item.children.is_empty();
        item.children = prune(document, std::mem::take(&mut item.children), named, kept_pages);
        let keep = match pin_destination(document, item.id, named) {
            Some(page) if kept_pages.contains_key(&page) => true,
            Some(_) => {
                // The item's own page is gone. It stays as a plain heading while it has children.
                clear_destination(document, item.id);
                !item.children.is_empty()
            }
            // A heading whose children all left with their pages has nothing to show.
            None => !had_children || !item.children.is_empty(),
        };
        if keep {
            kept.push(item);
        }
    }
    kept
}

fn link(document: &mut Document, items: &[Item], parent: ObjectId) {
    for (index, item) in items.iter().enumerate() {
        link(document, &item.children, item.id);
        let previous = index.checked_sub(1).map(|position| items[position].id);
        let next = items.get(index + 1).map(|sibling| sibling.id);
        let Ok(dict) = document.get_dictionary_mut(item.id) else {
            continue;
        };
        dict.set("Parent", parent);
        set_or_remove(dict, "Prev", previous);
        set_or_remove(dict, "Next", next);
        set_or_remove(dict, "First", item.children.first().map(|child| child.id));
        set_or_remove(dict, "Last", item.children.last().map(|child| child.id));
        match descendant_count(item) {
            Some(count) => dict.set("Count", count),
            None => {
                dict.remove(b"Count");
            }
        }
        dict.remove(STRUCTURE_ELEMENT_KEY);
    }
}

// Rows the item takes in the outline panel: itself, plus its descendants while it is open.
fn visible_count(item: &Item) -> i64 {
    let below: i64 = if item.open { item.children.iter().map(visible_count).sum() } else { 0 };
    1 + below
}

// /Count of an item (ISO 32000-1, 12.3.3): rows shown below it when open, negated when closed.
fn descendant_count(item: &Item) -> Option<i64> {
    if item.children.is_empty() {
        return None;
    }
    let below: i64 = item.children.iter().map(visible_count).sum();
    Some(if item.open { below } else { -below })
}

fn set_or_remove(dict: &mut Dictionary, key: &str, target: Option<ObjectId>) {
    match target {
        Some(id) => dict.set(key, id),
        None => {
            dict.remove(key.as_bytes());
        }
    }
}

fn reference(dict: &Dictionary, key: &[u8]) -> Option<ObjectId> {
    dict.get(key).and_then(Object::as_reference).ok()
}

#[cfg(test)]
mod tests {
    use crate::pdf::service::page_composer::{compose, PageRef};
    use crate::pdf::service::test_support::{outline_rows, sample_document, set_outline, Bookmark};
    use lopdf::{Document, Object};

    fn pages(source_index: usize, numbers: &[u32]) -> Vec<PageRef> {
        numbers
            .iter()
            .map(|&page_number| PageRef { source_index, page_number, extra_rotation: 0 })
            .collect()
    }

    fn book() -> Document {
        let mut document = sample_document("P", 4);
        let outline = [
            Bookmark::new("Intro", 1),
            Bookmark::new("Body", 2).with_children(vec![Bookmark::new("Detail", 3)]),
            Bookmark::new("End", 4),
        ];
        set_outline(&mut document, &outline);
        document
    }

    fn count_of(document: &Document, title: &str) -> Option<i64> {
        document
            .objects
            .values()
            .filter_map(|object| object.as_dict().ok())
            .find(|dict| dict.get(b"Title").and_then(Object::as_str).map(|bytes| bytes == title.as_bytes()).unwrap_or(false))
            .and_then(|dict| dict.get(b"Count").and_then(Object::as_i64).ok())
    }

    fn root_count(document: &Document) -> i64 {
        let catalog = document.catalog().unwrap();
        let root = document.get_dict_in_dict(catalog, b"Outlines").unwrap();
        root.get(b"Count").and_then(Object::as_i64).unwrap()
    }

    #[test]
    fn keeps_every_bookmark_when_no_page_is_removed() {
        let source = book();
        let output = compose(&[&source], &pages(0, &[1, 2, 3, 4])).unwrap();
        assert_eq!(outline_rows(&output), vec!["Intro@1", "Body@2", "  Detail@3", "End@4"]);
        assert_eq!(root_count(&output), 4);
        assert_eq!(count_of(&output, "Body"), Some(1));
    }

    #[test]
    fn follows_pages_to_their_new_position() {
        let source = book();
        let output = compose(&[&source], &pages(0, &[4, 3, 2, 1])).unwrap();
        assert_eq!(outline_rows(&output), vec!["Intro@4", "Body@3", "  Detail@2", "End@1"]);
    }

    #[test]
    fn drops_bookmarks_of_removed_pages() {
        let source = book();
        let output = compose(&[&source], &pages(0, &[1, 4])).unwrap();
        assert_eq!(outline_rows(&output), vec!["Intro@1", "End@2"]);
        assert_eq!(root_count(&output), 2);
    }

    #[test]
    fn a_parent_without_its_page_stays_as_a_heading_for_its_children() {
        let source = book();
        let output = compose(&[&source], &pages(0, &[1, 3])).unwrap();
        assert_eq!(outline_rows(&output), vec!["Intro@1", "Body@-", "  Detail@2"]);
    }

    #[test]
    fn writes_no_outline_when_no_bookmark_survives() {
        let mut source = sample_document("P", 2);
        set_outline(&mut source, &[Bookmark::new("Only", 1)]);
        let output = compose(&[&source], &pages(0, &[2])).unwrap();
        assert!(!output.catalog().unwrap().has(b"Outlines"));
    }

    #[test]
    fn joins_the_outlines_of_merged_sources() {
        let mut first = sample_document("A", 2);
        set_outline(&mut first, &[Bookmark::new("First", 2)]);
        let mut second = sample_document("B", 1);
        set_outline(&mut second, &[Bookmark::new("Second", 1)]);
        let mut selection = pages(0, &[1, 2]);
        selection.extend(pages(1, &[1]));
        let output = compose(&[&first, &second], &selection).unwrap();
        assert_eq!(outline_rows(&output), vec!["First@2", "Second@3"]);
    }

    #[test]
    fn a_closed_parent_keeps_a_negative_count() {
        let mut source = sample_document("P", 3);
        let outline = [Bookmark::new("Part", 1).with_children(vec![Bookmark::new("One", 2), Bookmark::new("Two", 3)])];
        set_outline(&mut source, &outline);
        let part = source
            .objects
            .values_mut()
            .filter_map(|object| object.as_dict_mut().ok())
            .find(|dict| dict.get(b"Title").and_then(Object::as_str).map(|bytes| bytes == b"Part").unwrap_or(false))
            .unwrap();
        part.set("Count", -2);

        let output = compose(&[&source], &pages(0, &[1, 2, 3])).unwrap();
        assert_eq!(count_of(&output, "Part"), Some(-2));
        assert_eq!(root_count(&output), 1);
    }
}
