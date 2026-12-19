// Fixtures for unit tests: small documents whose pages carry a text label.
use std::collections::HashMap;
use std::path::Path;

use lopdf::content::{Content, Operation};
use lopdf::{dictionary, Document, Object, ObjectId, Stream};

const PAGE_WIDTH: i64 = 200;
const PAGE_HEIGHT: i64 = 300;

// Builds a document with `count` pages labelled "<prefix>1", "<prefix>2", ...
// MediaBox sits on the page tree root so tests also cover inheritance.
pub fn sample_document(prefix: &str, count: u32) -> Document {
    let mut document = Document::with_version("1.5");
    let pages_id = document.new_object_id();
    let font_id = document.add_object(dictionary! {
        "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica",
    });
    let resources_id = document.add_object(dictionary! { "Font" => dictionary! { "F1" => font_id } });

    let kids: Vec<Object> = (1..=count)
        .map(|index| {
            let content = Content {
                operations: vec![
                    Operation::new("BT", vec![]),
                    Operation::new("Tf", vec!["F1".into(), 24.into()]),
                    Operation::new("Td", vec![20.into(), 150.into()]),
                    Operation::new("Tj", vec![Object::string_literal(format!("{prefix}{index}"))]),
                    Operation::new("ET", vec![]),
                ],
            };
            let content_id = document.add_object(Stream::new(dictionary! {}, content.encode().unwrap()));
            document
                .add_object(dictionary! {
                    "Type" => "Page", "Parent" => pages_id, "Contents" => content_id,
                })
                .into()
        })
        .collect();

    document.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => kids,
            "Count" => count as i64,
            "Resources" => resources_id,
            "MediaBox" => vec![0.into(), 0.into(), PAGE_WIDTH.into(), PAGE_HEIGHT.into()],
        }),
    );
    let catalog_id = document.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
    document.trailer.set("Root", catalog_id);
    document
}

// Builds a document with `count` empty pages, each shown turned clockwise by `rotation` degrees.
pub fn blank_document(count: u32, rotation: i64) -> Document {
    let mut document = Document::with_version("1.5");
    let pages_id = document.new_object_id();
    let kids: Vec<Object> = (0..count)
        .map(|_| {
            document
                .add_object(dictionary! {
                    "Type" => "Page",
                    "Parent" => pages_id,
                    "MediaBox" => vec![0.into(), 0.into(), PAGE_WIDTH.into(), PAGE_HEIGHT.into()],
                    "Rotate" => rotation,
                })
                .into()
        })
        .collect();
    document.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => count as i64 }),
    );
    let catalog_id = document.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
    document.trailer.set("Root", catalog_id);
    document
}

pub fn write_sample(path: &Path, prefix: &str, count: u32) {
    sample_document(prefix, count).save(path).unwrap();
}

// Reads back the label drawn on each page, in page order.
pub fn page_labels(document: &Document) -> Vec<String> {
    document
        .get_pages()
        .values()
        .map(|&page_id| {
            let content = Content::decode(&document.get_page_content(page_id)).unwrap();
            content
                .operations
                .iter()
                .find(|operation| operation.operator == "Tj")
                .and_then(|operation| operation.operands.first())
                .and_then(|operand| operand.as_str().ok())
                .map(|bytes| String::from_utf8_lossy(bytes).into_owned())
                .unwrap_or_default()
        })
        .collect()
}

pub fn page_id(document: &Document, page_number: u32) -> ObjectId {
    *document.get_pages().get(&page_number).unwrap()
}

pub fn set_title(document: &mut Document, title: &str) {
    let info_id = document.add_object(dictionary! { "Title" => Object::string_literal(title) });
    document.trailer.set("Info", info_id);
}

// True when any stream of the document holds `needle`, whether or not a page still shows it.
pub fn holds_bytes(document: &Document, needle: &[u8]) -> bool {
    document
        .objects
        .values()
        .filter_map(|object| object.as_stream().ok())
        .any(|stream| stream.content.windows(needle.len()).any(|window| window == needle))
}

fn add_annotation(document: &mut Document, page_number: u32, annotation: lopdf::Dictionary) -> ObjectId {
    let page_id = page_id(document, page_number);
    let annotation_id = document.add_object(annotation);
    let page = document.get_dictionary_mut(page_id).unwrap();
    let mut annotations = page.get(b"Annots").and_then(Object::as_array).cloned().unwrap_or_default();
    annotations.push(annotation_id.into());
    page.set("Annots", annotations);
    annotation_id
}

// Adds a link annotation on a page. `destination` is written as its /Dest.
pub fn add_link(document: &mut Document, page_number: u32, destination: Object) -> ObjectId {
    let link = dictionary! {
        "Type" => "Annot",
        "Subtype" => "Link",
        "Rect" => vec![10.into(), 10.into(), 60.into(), 30.into()],
        "P" => page_id(document, page_number),
        "Dest" => destination,
    };
    add_annotation(document, page_number, link)
}

// Adds a text field with one widget on a page, creating the form dictionary on first use.
pub fn add_text_field(document: &mut Document, page_number: u32, name: &str) -> ObjectId {
    let field = dictionary! {
        "Type" => "Annot",
        "Subtype" => "Widget",
        "FT" => "Tx",
        "T" => Object::string_literal(name),
        "Rect" => vec![10.into(), 40.into(), 110.into(), 60.into()],
        "P" => page_id(document, page_number),
    };
    let field_id = add_annotation(document, page_number, field);

    let font_id = document.add_object(dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica" });
    let catalog = document.catalog_mut().unwrap();
    if !catalog.has(b"AcroForm") {
        catalog.set(
            "AcroForm",
            dictionary! {
                "Fields" => Vec::<Object>::new(),
                "DA" => Object::string_literal("/Helv 0 Tf 0 g"),
                "DR" => dictionary! { "Font" => dictionary! { "Helv" => font_id } },
            },
        );
    }
    let form = catalog.get_mut(b"AcroForm").and_then(Object::as_dict_mut).unwrap();
    form.get_mut(b"Fields").and_then(Object::as_array_mut).unwrap().push(field_id.into());
    field_id
}

pub struct Bookmark {
    pub title: &'static str,
    pub page: u32,
    pub children: Vec<Bookmark>,
}

impl Bookmark {
    pub fn new(title: &'static str, page: u32) -> Self {
        Self { title, page, children: Vec::new() }
    }

    pub fn with_children(mut self, children: Vec<Bookmark>) -> Self {
        self.children = children;
        self
    }
}

// Writes an outline whose items are all open and lead to their page with an explicit destination.
pub fn set_outline(document: &mut Document, bookmarks: &[Bookmark]) -> ObjectId {
    let root_id = document.new_object_id();
    let (ids, rows) = write_bookmarks(document, bookmarks, root_id);
    let root = dictionary! { "Type" => "Outlines", "First" => ids[0], "Last" => ids[ids.len() - 1], "Count" => rows };
    document.objects.insert(root_id, Object::Dictionary(root));
    document.catalog_mut().unwrap().set("Outlines", root_id);
    root_id
}

// Returns the ids of the written siblings and the number of rows they show.
fn write_bookmarks(document: &mut Document, bookmarks: &[Bookmark], parent: ObjectId) -> (Vec<ObjectId>, i64) {
    let pages = document.get_pages();
    let ids: Vec<ObjectId> = bookmarks.iter().map(|_| document.new_object_id()).collect();
    let mut rows = 0;
    for (index, bookmark) in bookmarks.iter().enumerate() {
        let mut item = dictionary! {
            "Title" => Object::string_literal(bookmark.title),
            "Parent" => parent,
            "Dest" => vec![pages[&bookmark.page].into(), "Fit".into()],
        };
        if index > 0 {
            item.set("Prev", ids[index - 1]);
        }
        if let Some(next) = ids.get(index + 1) {
            item.set("Next", *next);
        }
        rows += 1;
        if !bookmark.children.is_empty() {
            let (child_ids, child_rows) = write_bookmarks(document, &bookmark.children, ids[index]);
            item.set("First", child_ids[0]);
            item.set("Last", child_ids[child_ids.len() - 1]);
            item.set("Count", child_rows);
            rows += child_rows;
        }
        document.objects.insert(ids[index], Object::Dictionary(item));
    }
    (ids, rows)
}

// Reads the outline depth-first as "<indent><title>@<page number>", with "-" for an item that
// leads nowhere. Panics when the links between the items are inconsistent.
pub fn outline_rows(document: &Document) -> Vec<String> {
    let numbers: HashMap<ObjectId, u32> = document.get_pages().into_iter().map(|(number, id)| (id, number)).collect();
    let mut rows = Vec::new();
    let Ok(Object::Reference(root_id)) = document.catalog().unwrap().get(b"Outlines") else {
        return rows;
    };
    let root = document.get_dictionary(*root_id).unwrap();
    let last = read_rows(document, *root_id, root, 0, &numbers, &mut rows);
    assert_eq!(reference(root, b"Last"), last, "outline root /Last");
    rows
}

// Appends the children of `parent` and returns the id of the last one.
fn read_rows(document: &Document, parent_id: ObjectId, parent: &lopdf::Dictionary, depth: usize, numbers: &HashMap<ObjectId, u32>, rows: &mut Vec<String>) -> Option<ObjectId> {
    let mut previous = None;
    let mut current = reference(parent, b"First");
    while let Some(id) = current {
        let item = document.get_dictionary(id).unwrap();
        let title = String::from_utf8_lossy(item.get(b"Title").unwrap().as_str().unwrap()).into_owned();
        assert_eq!(reference(item, b"Parent"), Some(parent_id), "/Parent of {title}");
        assert_eq!(reference(item, b"Prev"), previous, "/Prev of {title}");
        let page = item
            .get(b"Dest")
            .and_then(Object::as_array)
            .ok()
            .and_then(|destination| destination.first())
            .and_then(|page| page.as_reference().ok())
            .and_then(|page_id| numbers.get(&page_id))
            .map(u32::to_string)
            .unwrap_or_else(|| "-".to_owned());
        rows.push(format!("{}{title}@{page}", "  ".repeat(depth)));
        let last_child = read_rows(document, id, item, depth + 1, numbers, rows);
        assert_eq!(reference(item, b"Last"), last_child, "/Last of {title}");
        previous = Some(id);
        current = reference(item, b"Next");
    }
    previous
}

fn reference(dict: &lopdf::Dictionary, key: &[u8]) -> Option<ObjectId> {
    dict.get(key).and_then(Object::as_reference).ok()
}
