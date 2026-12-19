// Draws extra content over an existing page. Works out how the page is displayed, so the
// caller can think in the reader's view, and adds a content stream and its resources without
// disturbing what the page already has.
use lopdf::content::{Content, Operation};
use lopdf::{Dictionary, Document, Object, ObjectId, Stream};

use crate::core::error::{AppError, AppResult};
use crate::pdf::service::page_composer::{flatten_page, normalize_rotation};

const BOX_LENGTH: usize = 4;
const SAVE_STATE: &[u8] = b"q\n";
const RESTORE_STATE: &[u8] = b"Q\n";

// A page as the reader sees it, after cropping and rotation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageFrame {
    // Displayed size in points.
    pub width: f32,
    pub height: f32,
    // `cm` matrix from display space to the page's own user space. Display space has its
    // origin at the bottom-left corner of the displayed page, with y pointing up.
    pub to_user_space: [f32; 6],
}

pub struct PageOverlay {
    page_id: ObjectId,
    frame: PageFrame,
    // The page's resources, own or inherited, as a copy that belongs to this page alone.
    resources: Dictionary,
}

impl PageOverlay {
    pub fn open(document: &Document, page_id: ObjectId) -> AppResult<Self> {
        let page = flatten_page(document, page_id)?;
        let frame = frame_of(document, &page)?;
        let resources = page.get(b"Resources").ok().and_then(|value| owned_dict(document, value)).unwrap_or_default();
        Ok(Self { page_id, frame, resources })
    }

    pub fn frame(&self) -> PageFrame {
        self.frame
    }

    // Makes `object` usable by the overlay content and returns its resource name. A name that
    // the page already uses is never taken.
    pub fn register(&mut self, document: &Document, category: &str, prefix: &str, object: ObjectId) -> Vec<u8> {
        let existing = self.resources.get(category.as_bytes()).ok().and_then(|value| owned_dict(document, value));
        let mut entries = existing.unwrap_or_default();
        let known = entries.iter().find(|(_, value)| value.as_reference().ok() == Some(object));
        if let Some((name, _)) = known {
            return name.clone();
        }
        let name = (0..)
            .map(|index| format!("{prefix}{index}").into_bytes())
            .find(|name| !entries.has(name))
            .expect("an unbounded range always yields a free name");
        entries.set(name.clone(), object);
        self.resources.set(category, entries);
        name
    }

    // Adds `operations`, given in display space, on top of the page.
    pub fn apply(self, document: &mut Document, operations: Vec<Operation>) -> AppResult<()> {
        let mut wrapped = Vec::with_capacity(operations.len() + 3);
        wrapped.push(Operation::new("q", vec![]));
        wrapped.push(Operation::new("cm", self.frame.to_user_space.iter().map(|&value| value.into()).collect()));
        wrapped.extend(operations);
        wrapped.push(Operation::new("Q", vec![]));
        let mut overlay = Content { operations: wrapped }.encode()?;

        let existing = document.get_page_contents(self.page_id);
        let mut contents: Vec<Object> = Vec::with_capacity(existing.len() + 2);
        if !existing.is_empty() {
            // The page's own content may leave the graphics state changed (a scaled or flipped
            // coordinate system is common). It is saved before and restored after that content,
            // so the overlay starts from the page's initial state.
            let save_id = document.add_object(Stream::new(Dictionary::new(), SAVE_STATE.to_vec()));
            contents.push(save_id.into());
            contents.extend(existing.into_iter().map(Object::Reference));
            overlay.splice(0..0, RESTORE_STATE.iter().copied());
        }
        let overlay_id = document.add_object(Stream::new(Dictionary::new(), overlay));
        contents.push(overlay_id.into());

        let page = document.get_dictionary_mut(self.page_id)?;
        page.set("Contents", contents);
        page.set("Resources", self.resources);
        Ok(())
    }
}

fn frame_of(document: &Document, page: &Dictionary) -> AppResult<PageFrame> {
    let media = page
        .get(b"MediaBox")
        .map_err(|_| AppError::InvalidArgument("the page has no size".into()))
        .and_then(|value| read_box(document, value))?;
    // Viewers show the crop box cut down to the media box. A crop box that is malformed or
    // lies outside the media box is ignored.
    let visible = page
        .get(b"CropBox")
        .ok()
        .and_then(|value| read_box(document, value).ok())
        .map(|crop| [crop[0].max(media[0]), crop[1].max(media[1]), crop[2].min(media[2]), crop[3].min(media[3])])
        .filter(|area| area[0] < area[2] && area[1] < area[3])
        .unwrap_or(media);
    let [left, bottom, right, top] = visible;
    let (width, height) = (right - left, top - bottom);
    let degrees = page.get(b"Rotate").and_then(Object::as_float).map(|value| value.round() as i32).unwrap_or(0);

    // The page is turned clockwise by `Rotate` when shown, so each matrix turns the overlay
    // the other way and moves its origin to the corner that ends up at the bottom-left.
    Ok(match normalize_rotation(degrees).unwrap_or(0) {
        90 => PageFrame { width: height, height: width, to_user_space: [0.0, 1.0, -1.0, 0.0, right, bottom] },
        180 => PageFrame { width, height, to_user_space: [-1.0, 0.0, 0.0, -1.0, right, top] },
        270 => PageFrame { width: height, height: width, to_user_space: [0.0, -1.0, 1.0, 0.0, left, top] },
        _ => PageFrame { width, height, to_user_space: [1.0, 0.0, 0.0, 1.0, left, bottom] },
    })
}

// Reads a rectangle as left, bottom, right, top, whichever corners the file lists first.
fn read_box(document: &Document, value: &Object) -> AppResult<[f32; BOX_LENGTH]> {
    let invalid = || AppError::InvalidArgument("the page size is malformed".into());
    let (_, items) = document.dereference(value)?;
    let items = items.as_array()?;
    if items.len() != BOX_LENGTH {
        return Err(invalid());
    }
    let mut numbers = [0.0; BOX_LENGTH];
    for (number, item) in numbers.iter_mut().zip(items) {
        let (_, item) = document.dereference(item)?;
        *number = item.as_float().map_err(|_| invalid())?;
    }
    let [x0, y0, x1, y1] = numbers;
    Ok([x0.min(x1), y0.min(y1), x0.max(x1), y0.max(y1)])
}

fn owned_dict(document: &Document, value: &Object) -> Option<Dictionary> {
    let (_, target) = document.dereference(value).ok()?;
    target.as_dict().ok().cloned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pdf::service::test_support::{page_id, page_labels, sample_document};
    use lopdf::dictionary;

    fn frame_with(media_box: [i64; 4], rotation: i64) -> PageFrame {
        let document = Document::with_version("1.7");
        let page = dictionary! {
            "MediaBox" => media_box.iter().map(|&value| value.into()).collect::<Vec<Object>>(),
            "Rotate" => rotation,
        };
        frame_of(&document, &page).unwrap()
    }

    // Applies a `cm` matrix to a point.
    fn map(matrix: [f32; 6], (x, y): (f32, f32)) -> (f32, f32) {
        (matrix[0] * x + matrix[2] * y + matrix[4], matrix[1] * x + matrix[3] * y + matrix[5])
    }

    #[test]
    fn upright_pages_only_shift_by_the_box_origin() {
        let frame = frame_with([10, 20, 210, 320], 0);
        assert_eq!((frame.width, frame.height), (200.0, 300.0));
        assert_eq!(map(frame.to_user_space, (0.0, 0.0)), (10.0, 20.0));
        assert_eq!(map(frame.to_user_space, (200.0, 300.0)), (210.0, 320.0));
    }

    #[test]
    fn rotated_pages_swap_sides_and_map_the_displayed_corners() {
        // Shown turned clockwise by 90 degrees, the page's top-left corner is at the top right.
        let quarter = frame_with([0, 0, 200, 300], 90);
        assert_eq!((quarter.width, quarter.height), (300.0, 200.0));
        assert_eq!(map(quarter.to_user_space, (0.0, 0.0)), (200.0, 0.0));
        assert_eq!(map(quarter.to_user_space, (300.0, 200.0)), (0.0, 300.0));

        let half = frame_with([0, 0, 200, 300], 180);
        assert_eq!(map(half.to_user_space, (0.0, 0.0)), (200.0, 300.0));
        assert_eq!(map(half.to_user_space, (200.0, 300.0)), (0.0, 0.0));

        let three_quarters = frame_with([0, 0, 200, 300], 270);
        assert_eq!((three_quarters.width, three_quarters.height), (300.0, 200.0));
        assert_eq!(map(three_quarters.to_user_space, (0.0, 0.0)), (0.0, 300.0));
        assert_eq!(map(three_quarters.to_user_space, (300.0, 200.0)), (200.0, 0.0));
    }

    #[test]
    fn the_crop_box_wins_over_the_media_box() {
        let document = Document::with_version("1.7");
        let page = dictionary! {
            "MediaBox" => vec![0.into(), 0.into(), 200.into(), 300.into()],
            "CropBox" => vec![50.into(), 50.into(), 150.into(), 250.into()],
        };
        let frame = frame_of(&document, &page).unwrap();
        assert_eq!((frame.width, frame.height), (100.0, 200.0));
        assert_eq!(map(frame.to_user_space, (0.0, 0.0)), (50.0, 50.0));
    }

    #[test]
    fn a_crop_box_is_cut_down_to_the_media_box() {
        let document = Document::with_version("1.7");
        // The corners are listed top-right first, and the crop box sticks out on two sides.
        let page = dictionary! {
            "MediaBox" => vec![200.into(), 300.into(), 0.into(), 0.into()],
            "CropBox" => vec![(-50).into(), 100.into(), 150.into(), 400.into()],
        };
        let frame = frame_of(&document, &page).unwrap();
        assert_eq!((frame.width, frame.height), (150.0, 200.0));
        assert_eq!(map(frame.to_user_space, (0.0, 0.0)), (0.0, 100.0));

        let outside = dictionary! {
            "MediaBox" => vec![0.into(), 0.into(), 200.into(), 300.into()],
            "CropBox" => vec![500.into(), 500.into(), 600.into(), 600.into()],
        };
        let frame = frame_of(&document, &outside).unwrap();
        assert_eq!((frame.width, frame.height), (200.0, 300.0));
    }

    #[test]
    fn keeps_the_page_content_and_its_inherited_resources() {
        let mut document = sample_document("P", 2);
        let first = page_id(&document, 1);
        let state_id = document.add_object(dictionary! { "Type" => "ExtGState", "ca" => 0.5 });

        let mut overlay = PageOverlay::open(&document, first).unwrap();
        let name = overlay.register(&document, "ExtGState", "Psk", state_id);
        assert_eq!(overlay.register(&document, "ExtGState", "Psk", state_id), name);
        overlay.apply(&mut document, vec![Operation::new("gs", vec![Object::Name(name.clone())])]).unwrap();

        // The label is still the first text shown, and the font the page inherited is reachable.
        assert_eq!(page_labels(&document), vec!["P1", "P2"]);
        let page = document.get_dictionary(first).unwrap();
        let resources = page.get(b"Resources").unwrap().as_dict().unwrap();
        assert!(document.get_dict_in_dict(resources, b"Font").unwrap().has(b"F1"));
        assert!(resources.get(b"ExtGState").unwrap().as_dict().unwrap().has(&name));
        assert_eq!(page.get(b"Contents").unwrap().as_array().unwrap().len(), 3);
        // The other page keeps sharing the untouched resources of the page tree.
        assert!(!document.get_dictionary(page_id(&document, 2)).unwrap().has(b"Resources"));
    }

    #[test]
    fn a_second_overlay_gets_a_name_of_its_own() {
        let mut document = sample_document("P", 1);
        let first = page_id(&document, 1);
        let mut names = Vec::new();
        for _ in 0..2 {
            let state_id = document.add_object(dictionary! { "Type" => "ExtGState", "ca" => 0.5 });
            let mut overlay = PageOverlay::open(&document, first).unwrap();
            names.push(overlay.register(&document, "ExtGState", "Psk", state_id));
            overlay.apply(&mut document, vec![]).unwrap();
        }
        assert_ne!(names[0], names[1]);
    }
}
