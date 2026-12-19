// Metrics of Helvetica, one of the standard fonts every PDF reader provides. Text drawn with it
// needs no embedded font; its width is needed to centre or right-align the text.
use crate::core::error::{AppError, AppResult};

pub const BASE_FONT_NAME: &str = "Helvetica";
// The single-byte encoding the text is written in.
pub const ENCODING_NAME: &str = "WinAnsiEncoding";

const FIRST_CHAR: u8 = 0x20;
const LAST_CHAR: u8 = 0x7E;
// Glyph space units per em.
const UNITS_PER_EM: f32 = 1000.0;
// Height of capital letters and digits above the baseline, in glyph space units.
const CAP_HEIGHT: f32 = 718.0;

// Advance widths of the printable ASCII characters, from the Adobe font metrics file of
// Helvetica, in glyph space units. The first entry is the space character.
const WIDTHS: [u16; (LAST_CHAR - FIRST_CHAR + 1) as usize] = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278, // space ! " # $ % & ' ( ) * + , - . /
    556, 556, 556, 556, 556, 556, 556, 556, 556, 556, 278, 278, 584, 584, 584, 556, // 0-9 : ; < = > ?
    1015, 667, 667, 722, 722, 667, 611, 778, 722, 278, 500, 667, 556, 833, 722, 778, // @ A-O
    667, 778, 722, 667, 611, 722, 667, 944, 667, 667, 611, 278, 278, 278, 469, 556, // P-Z [ \ ] ^ _
    333, 556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500, 222, 833, 556, 556, // ` a-o
    556, 556, 333, 500, 278, 556, 500, 722, 500, 500, 500, 334, 260, 334, 584, // p-z { | } ~
];

// Width of `text` set at `font_size` points. Fails for characters outside printable ASCII,
// which this module has no metrics for.
pub fn text_width(text: &str, font_size: f32) -> AppResult<f32> {
    let mut units: u32 = 0;
    for character in text.chars() {
        let code = u8::try_from(character).ok().filter(|code| (FIRST_CHAR..=LAST_CHAR).contains(code));
        let code = code.ok_or_else(|| AppError::InvalidArgument(format!("'{character}' cannot be printed as a page number")))?;
        units += u32::from(WIDTHS[usize::from(code - FIRST_CHAR)]);
    }
    Ok(units as f32 / UNITS_PER_EM * font_size)
}

pub fn cap_height(font_size: f32) -> f32 {
    CAP_HEIGHT / UNITS_PER_EM * font_size
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measures_digits_and_punctuation() {
        // Ten digits are 556 units each.
        assert!((text_width("0123456789", 10.0).unwrap() - 55.6).abs() < 1e-3);
        // "1 / 2": 556 + 278 + 278 + 278 + 556.
        assert!((text_width("1 / 2", 1000.0).unwrap() - 1946.0).abs() < 1e-2);
        assert_eq!(text_width("", 12.0).unwrap(), 0.0);
    }

    #[test]
    fn rejects_characters_without_metrics() {
        assert!(text_width("3쪽", 12.0).is_err());
        assert!(text_width("a\tb", 12.0).is_err());
        assert!(text_width("é", 12.0).is_err());
    }

    #[test]
    fn covers_the_whole_printable_range() {
        let printable: String = (FIRST_CHAR..=LAST_CHAR).map(char::from).collect();
        assert_eq!(printable.len(), WIDTHS.len());
        assert!(text_width(&printable, 12.0).is_ok());
    }
}
