// Fixtures for unit tests: small documents whose pages carry a text label.
use std::path::Path;

use lopdf::content::{Content, Operation};
use lopdf::{dictionary, Document, Object, Stream};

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
