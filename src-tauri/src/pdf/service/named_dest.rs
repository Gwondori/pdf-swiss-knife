// Named destinations of a source document, and rewriting them into explicit arrays.
// A composed document does not keep the source name trees, so every destination that
// survives has to name its page directly.
use std::collections::{HashMap, HashSet};

use lopdf::{Dictionary, Document, Object, ObjectId};

// A name tree leaf lists its entries as alternating keys and values.
const NAME_TREE_ENTRY_LENGTH: usize = 2;
const GO_TO_ACTION: &[u8] = b"GoTo";

#[derive(Debug, Default)]
pub struct NamedDestinations {
    by_name: HashMap<Vec<u8>, Vec<Object>>,
}

impl NamedDestinations {
    // Reads the catalog's /Dests dictionary (PDF 1.1) and its /Names /Dests name tree.
    pub fn collect(document: &Document, catalog: &Dictionary) -> Self {
        let mut by_name = HashMap::new();
        if let Ok(dests) = document.get_dict_in_dict(catalog, b"Dests") {
            for (name, value) in dests.iter() {
                if let Some(array) = destination_array(document, value) {
                    by_name.entry(name.clone()).or_insert(array);
                }
            }
        }
        let tree = document
            .get_dict_in_dict(catalog, b"Names")
            .and_then(|names| document.get_dict_in_dict(names, b"Dests"));
        if let Ok(root) = tree {
            collect_name_tree(document, root, &mut by_name);
        }
        Self { by_name }
    }

    // Explicit array for a destination given as an array, a name, a string or a /D dictionary.
    fn explicit(&self, document: &Document, destination: &Object) -> Option<Vec<Object>> {
        match resolve(document, destination) {
            Object::Name(name) | Object::String(name, _) => self.by_name.get(name).cloned(),
            other => destination_array(document, other),
        }
    }
}

// Rewrites the /Dest or the GoTo action of an outline item or annotation into an explicit
// array. Returns the page it leads to, or None when it does not lead to a page of this document.
pub fn pin_destination(document: &mut Document, holder_id: ObjectId, named: &NamedDestinations) -> Option<ObjectId> {
    let holder = document.get_dictionary(holder_id).ok()?;
    if let Ok(destination) = holder.get(b"Dest") {
        let array = named.explicit(document, destination)?;
        let page = target_page(&array);
        document.get_dictionary_mut(holder_id).ok()?.set("Dest", array);
        return page;
    }

    let action = holder.get(b"A").ok()?;
    let action_id = action.as_reference().ok();
    let action_dict = resolve(document, action).as_dict().ok()?;
    if action_dict.get(b"S").and_then(Object::as_name).ok()? != GO_TO_ACTION {
        return None;
    }
    let array = named.explicit(document, action_dict.get(b"D").ok()?)?;
    let page = target_page(&array);
    let action_dict = match action_id {
        Some(id) => document.get_dictionary_mut(id).ok()?,
        None => document.get_dictionary_mut(holder_id).ok()?.get_mut(b"A").and_then(Object::as_dict_mut).ok()?,
    };
    action_dict.set("D", array);
    page
}

// Removes whatever an outline item or annotation does when it is activated.
pub fn clear_destination(document: &mut Document, holder_id: ObjectId) {
    if let Ok(holder) = document.get_dictionary_mut(holder_id) {
        holder.remove(b"Dest");
        holder.remove(b"A");
    }
}

fn target_page(destination: &[Object]) -> Option<ObjectId> {
    destination.first().and_then(|page| page.as_reference().ok())
}

// A destination value is either the array itself or a dictionary holding it in /D.
fn destination_array(document: &Document, value: &Object) -> Option<Vec<Object>> {
    match resolve(document, value) {
        Object::Array(array) => Some(array.clone()),
        Object::Dictionary(dict) => dict.get_deref(b"D", document).and_then(Object::as_array).ok().cloned(),
        _ => None,
    }
}

fn collect_name_tree<'a>(document: &'a Document, root: &'a Dictionary, by_name: &mut HashMap<Vec<u8>, Vec<Object>>) {
    let mut pending = vec![root];
    // Guards against a malformed tree whose nodes refer back to each other.
    let mut visited: HashSet<ObjectId> = HashSet::new();
    while let Some(node) = pending.pop() {
        if let Ok(entries) = node.get_deref(b"Names", document).and_then(Object::as_array) {
            for entry in entries.chunks_exact(NAME_TREE_ENTRY_LENGTH) {
                let name = resolve(document, &entry[0]).as_str().ok();
                if let (Some(name), Some(array)) = (name, destination_array(document, &entry[1])) {
                    by_name.entry(name.to_vec()).or_insert(array);
                }
            }
        }
        if let Ok(kids) = node.get_deref(b"Kids", document).and_then(Object::as_array) {
            for kid_id in kids.iter().filter_map(|kid| kid.as_reference().ok()) {
                if visited.insert(kid_id) {
                    if let Ok(kid) = document.get_dictionary(kid_id) {
                        pending.push(kid);
                    }
                }
            }
        }
    }
}

// Follows references. An object that cannot be reached resolves to itself.
fn resolve<'a>(document: &'a Document, object: &'a Object) -> &'a Object {
    document.dereference(object).map(|(_, target)| target).unwrap_or(object)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pdf::service::test_support::{page_id, sample_document};
    use lopdf::dictionary;

    // A catalog with one name in the PDF 1.1 dictionary and one in a two level name tree.
    fn document_with_names() -> (Document, Dictionary) {
        let mut document = sample_document("P", 3);
        let (first, second) = (page_id(&document, 1), page_id(&document, 2));
        let leaf_id = document.add_object(dictionary! {
            "Names" => vec![
                Object::string_literal("chapter"),
                Object::Dictionary(dictionary! { "D" => vec![second.into(), "Fit".into()] }),
            ],
        });
        let tree_id = document.add_object(dictionary! { "Kids" => vec![leaf_id.into()] });
        let catalog = dictionary! {
            "Dests" => dictionary! { "cover" => vec![first.into(), "Fit".into()] },
            "Names" => dictionary! { "Dests" => tree_id },
        };
        (document, catalog)
    }

    #[test]
    fn pins_names_from_the_dictionary_and_the_name_tree() {
        let (mut document, catalog) = document_with_names();
        let named = NamedDestinations::collect(&document, &catalog);
        let (first, second) = (page_id(&document, 1), page_id(&document, 2));

        let by_name = document.add_object(dictionary! { "Dest" => Object::Name(b"cover".to_vec()) });
        assert_eq!(pin_destination(&mut document, by_name, &named), Some(first));
        assert!(document.get_dictionary(by_name).unwrap().get(b"Dest").unwrap().as_array().is_ok());

        let by_string = document.add_object(dictionary! { "Dest" => Object::string_literal("chapter") });
        assert_eq!(pin_destination(&mut document, by_string, &named), Some(second));
    }

    #[test]
    fn pins_go_to_actions_and_ignores_other_actions() {
        let (mut document, catalog) = document_with_names();
        let named = NamedDestinations::collect(&document, &catalog);
        let second = page_id(&document, 2);

        let action_id = document.add_object(dictionary! { "S" => "GoTo", "D" => Object::string_literal("chapter") });
        let shared = document.add_object(dictionary! { "A" => action_id });
        assert_eq!(pin_destination(&mut document, shared, &named), Some(second));
        assert!(document.get_dictionary(action_id).unwrap().get(b"D").unwrap().as_array().is_ok());

        let inline = document.add_object(dictionary! {
            "A" => dictionary! { "S" => "GoTo", "D" => Object::Name(b"cover".to_vec()) },
        });
        assert!(pin_destination(&mut document, inline, &named).is_some());

        let web = document.add_object(dictionary! {
            "A" => dictionary! { "S" => "URI", "URI" => Object::string_literal("https://example.com") },
        });
        assert_eq!(pin_destination(&mut document, web, &named), None);
    }

    #[test]
    fn unknown_names_lead_nowhere() {
        let (mut document, catalog) = document_with_names();
        let named = NamedDestinations::collect(&document, &catalog);
        let holder = document.add_object(dictionary! { "Dest" => Object::string_literal("missing") });
        assert_eq!(pin_destination(&mut document, holder, &named), None);
    }
}
