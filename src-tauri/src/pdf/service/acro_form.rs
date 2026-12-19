// Carries interactive form definitions into a composed document. Fields whose widgets all sat
// on removed pages are dropped, and the forms of several sources are merged into one /AcroForm.
use std::collections::HashSet;

use lopdf::{dictionary, Dictionary, Document, Object, ObjectId};

const WIDGET_SUBTYPE: &[u8] = b"Widget";
// Entries a field takes from the form dictionary when it has none of its own.
const FORM_DEFAULT_KEYS: [&[u8]; 2] = [b"DA", b"Q"];
// Entries rebuilt here, and XFA, which describes the source document as a whole.
const REBUILT_FORM_KEYS: [&[u8]; 3] = [b"Fields", b"CO", b"XFA"];
const WRAPPER_NAME_PREFIX: &str = "form";

// Builds the form dictionary of the composed document from the catalogs of its sources, in
// source order. `widgets` holds every annotation on a page that survives.
pub fn carry_over(document: &mut Document, catalogs: &[&Dictionary], widgets: &HashSet<ObjectId>) -> Option<ObjectId> {
    let mut merged: Option<Dictionary> = None;
    let mut fields: Vec<Object> = Vec::new();
    let mut calculation_order: Vec<ObjectId> = Vec::new();
    let mut taken_names: HashSet<Vec<u8>> = HashSet::new();
    let mut dead: HashSet<ObjectId> = HashSet::new();
    let mut visited: HashSet<ObjectId> = HashSet::new();

    for catalog in catalogs {
        let Ok(form) = document.get_dict_in_dict(catalog, b"AcroForm").cloned() else {
            continue;
        };
        let mut survivors = Vec::new();
        for field_id in reference_list(document, &form, b"Fields") {
            if prune_field(document, field_id, widgets, &mut dead, &mut visited) {
                survivors.push(field_id);
            }
        }
        if survivors.is_empty() {
            continue;
        }
        calculation_order.extend(reference_list(document, &form, b"CO"));

        match merged.as_mut() {
            None => merged = Some(form_defaults(&form)),
            Some(target) => {
                push_down_defaults(document, target, &form, &survivors);
                merge_default_resources(document, target, &form);
                if form.get(b"NeedAppearances").and_then(Object::as_bool).unwrap_or(false) {
                    target.set("NeedAppearances", true);
                }
            }
        }
        fields.extend(claim_names(document, survivors, &mut taken_names));
    }

    let mut form = merged?;
    form.set("Fields", fields);
    let order: Vec<Object> = calculation_order
        .into_iter()
        .filter(|id| !dead.contains(id))
        .map(Object::Reference)
        .collect();
    if !order.is_empty() {
        form.set("CO", order);
    }
    Some(document.add_object(form))
}

// Drops the widgets of a field that sit on removed pages. Returns false when nothing is left.
fn prune_field(document: &mut Document, id: ObjectId, widgets: &HashSet<ObjectId>, dead: &mut HashSet<ObjectId>, visited: &mut HashSet<ObjectId>) -> bool {
    // A field reached twice belongs to a malformed tree and is left as it is.
    if !visited.insert(id) {
        return !dead.contains(&id);
    }
    let Ok(field) = document.get_dictionary(id) else {
        dead.insert(id);
        return false;
    };
    let is_widget = field.get(b"Subtype").and_then(Object::as_name).map(|name| name == WIDGET_SUBTYPE).unwrap_or(false);
    let kids = reference_list(document, field, b"Kids");

    let alive = if kids.is_empty() {
        // A field without any widget holds a value only and is kept.
        !is_widget || widgets.contains(&id)
    } else {
        let mut kept = Vec::with_capacity(kids.len());
        for kid_id in kids {
            if prune_field(document, kid_id, widgets, dead, visited) {
                kept.push(Object::Reference(kid_id));
            }
        }
        let alive = !kept.is_empty();
        if let (true, Ok(field)) = (alive, document.get_dictionary_mut(id)) {
            field.set("Kids", kept);
        }
        alive
    };
    if !alive {
        dead.insert(id);
    }
    alive
}

fn form_defaults(form: &Dictionary) -> Dictionary {
    let mut defaults = form.clone();
    for key in REBUILT_FORM_KEYS {
        defaults.remove(key);
    }
    defaults
}

// The merged form dictionary is shared, so a field can no longer rely on the defaults of its
// own source. Writes them onto the source's top-level fields, from where they are inherited.
fn push_down_defaults(document: &mut Document, target: &Dictionary, form: &Dictionary, field_ids: &[ObjectId]) {
    for key in FORM_DEFAULT_KEYS {
        let Ok(value) = form.get(key) else {
            continue;
        };
        if target.get(key).ok() == Some(value) {
            continue;
        }
        for field_id in field_ids {
            if let Ok(field) = document.get_dictionary_mut(*field_id) {
                if !field.has(key) {
                    field.set(key.to_vec(), value.clone());
                }
            }
        }
    }
}

// Adds the default resources (fonts and the like) of `form` to the merged form. A name that is
// already taken keeps its first meaning.
fn merge_default_resources(document: &Document, target: &mut Dictionary, form: &Dictionary) {
    let Some(incoming) = owned_dict(document, form.get(b"DR").ok()) else {
        return;
    };
    let mut resources = owned_dict(document, target.get(b"DR").ok()).unwrap_or_default();
    for (category, value) in incoming.iter() {
        if !resources.has(category) {
            resources.set(category.clone(), value.clone());
            continue;
        }
        let existing = owned_dict(document, resources.get(category).ok());
        let additions = owned_dict(document, Some(value));
        if let (Some(mut existing), Some(additions)) = (existing, additions) {
            for (name, entry) in additions.iter() {
                if !existing.has(name) {
                    existing.set(name.clone(), entry.clone());
                }
            }
            resources.set(category.clone(), existing);
        }
    }
    target.set("DR", resources);
}

// Two fields with the same full name are one field to a viewer. When a source brings a name
// that is taken, its fields go under a new parent, which prefixes their full names.
fn claim_names(document: &mut Document, field_ids: Vec<ObjectId>, taken_names: &mut HashSet<Vec<u8>>) -> Vec<Object> {
    let names: Vec<Vec<u8>> = field_ids.iter().filter_map(|id| field_name(document, *id)).collect();
    if !names.iter().any(|name| taken_names.contains(name)) {
        taken_names.extend(names);
        return field_ids.into_iter().map(Object::Reference).collect();
    }

    let wrapper_name = (1..)
        .map(|index| format!("{WRAPPER_NAME_PREFIX}{index}").into_bytes())
        .find(|name| !taken_names.contains(name))
        .expect("an unbounded range always yields a free name");
    let kids: Vec<Object> = field_ids.iter().copied().map(Object::Reference).collect();
    let wrapper_id = document.add_object(dictionary! {
        "T" => Object::string_literal(wrapper_name.clone()),
        "Kids" => kids,
    });
    for field_id in field_ids {
        if let Ok(field) = document.get_dictionary_mut(field_id) {
            field.set("Parent", wrapper_id);
        }
    }
    taken_names.insert(wrapper_name);
    vec![Object::Reference(wrapper_id)]
}

fn field_name(document: &Document, id: ObjectId) -> Option<Vec<u8>> {
    let field = document.get_dictionary(id).ok()?;
    field.get_deref(b"T", document).and_then(Object::as_str).ok().map(<[u8]>::to_vec)
}

// References listed under `key`, whether the array is written inline or referenced.
fn reference_list(document: &Document, dict: &Dictionary, key: &[u8]) -> Vec<ObjectId> {
    dict.get_deref(key, document)
        .and_then(Object::as_array)
        .map(|items| items.iter().filter_map(|item| item.as_reference().ok()).collect())
        .unwrap_or_default()
}

fn owned_dict(document: &Document, object: Option<&Object>) -> Option<Dictionary> {
    let (_, target) = document.dereference(object?).ok()?;
    target.as_dict().ok().cloned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pdf::service::test_support::{add_text_field, sample_document};

    fn widgets_of(document: &Document, pages: &[u32]) -> HashSet<ObjectId> {
        let page_ids = document.get_pages();
        pages
            .iter()
            .flat_map(|number| {
                let page = document.get_dictionary(page_ids[number]).unwrap();
                reference_list(document, page, b"Annots")
            })
            .collect()
    }

    fn field_names(document: &Document, form_id: ObjectId) -> Vec<String> {
        let form = document.get_dictionary(form_id).unwrap();
        reference_list(document, form, b"Fields")
            .into_iter()
            .map(|id| String::from_utf8(field_name(document, id).unwrap()).unwrap())
            .collect()
    }

    #[test]
    fn drops_fields_whose_page_was_removed() {
        let mut document = sample_document("P", 2);
        add_text_field(&mut document, 1, "name");
        add_text_field(&mut document, 2, "address");
        let catalog = document.catalog().unwrap().clone();

        let widgets = widgets_of(&document, &[2]);
        let form_id = carry_over(&mut document, &[&catalog], &widgets).unwrap();
        assert_eq!(field_names(&document, form_id), vec!["address"]);
    }

    #[test]
    fn no_form_is_written_when_no_field_survives() {
        let mut document = sample_document("P", 2);
        add_text_field(&mut document, 1, "name");
        let catalog = document.catalog().unwrap().clone();
        let widgets = widgets_of(&document, &[2]);
        assert!(carry_over(&mut document, &[&catalog], &widgets).is_none());
    }

    #[test]
    fn keeps_default_resources_and_appearance_of_the_form() {
        let mut document = sample_document("P", 1);
        add_text_field(&mut document, 1, "name");
        let catalog = document.catalog().unwrap().clone();
        let widgets = widgets_of(&document, &[1]);
        let form_id = carry_over(&mut document, &[&catalog], &widgets).unwrap();
        let form = document.get_dictionary(form_id).unwrap();
        assert!(form.has(b"DA"));
        assert!(document.get_dict_in_dict(form, b"DR").unwrap().has(b"Font"));
    }
}
