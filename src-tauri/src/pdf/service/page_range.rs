// Parses page selections such as "1-3, 5, 8-" against a page count.
use std::ops::RangeInclusive;

use crate::core::error::{AppError, AppResult};

const GROUP_SEPARATOR: char = ',';
const RANGE_SEPARATOR: char = '-';

// Each comma separated group becomes one range. An open end ("8-") runs to the last page.
pub fn parse_groups(text: &str, page_count: u32) -> AppResult<Vec<RangeInclusive<u32>>> {
    let groups: Vec<RangeInclusive<u32>> = text
        .split(GROUP_SEPARATOR)
        .map(str::trim)
        .filter(|group| !group.is_empty())
        .map(|group| parse_group(group, page_count))
        .collect::<AppResult<_>>()?;
    if groups.is_empty() {
        return Err(AppError::InvalidArgument("page selection is empty".into()));
    }
    Ok(groups)
}

// Flattens a selection into page numbers in the order given. Empty text selects every page.
pub fn parse_pages(text: Option<&str>, page_count: u32) -> AppResult<Vec<u32>> {
    match text.map(str::trim).filter(|value| !value.is_empty()) {
        None => Ok((1..=page_count).collect()),
        Some(value) => Ok(parse_groups(value, page_count)?.into_iter().flatten().collect()),
    }
}

// Splits 1..=page_count into chunks of `size` pages.
pub fn chunk(page_count: u32, size: u32) -> AppResult<Vec<RangeInclusive<u32>>> {
    if size == 0 {
        return Err(AppError::InvalidArgument("chunk size must be at least 1".into()));
    }
    Ok((1..=page_count)
        .step_by(size as usize)
        .map(|start| start..=(start + size - 1).min(page_count))
        .collect())
}

fn parse_group(group: &str, page_count: u32) -> AppResult<RangeInclusive<u32>> {
    let (start, end) = match group.split_once(RANGE_SEPARATOR) {
        None => {
            let page = parse_number(group)?;
            (page, page)
        }
        Some((start, end)) => {
            let start = if start.trim().is_empty() { 1 } else { parse_number(start)? };
            let end = if end.trim().is_empty() { page_count } else { parse_number(end)? };
            (start, end)
        }
    };
    if start == 0 || end == 0 || start > end || end > page_count {
        return Err(AppError::InvalidArgument(format!(
            "page range '{group}' is outside 1-{page_count}"
        )));
    }
    Ok(start..=end)
}

fn parse_number(text: &str) -> AppResult<u32> {
    text.trim()
        .parse()
        .map_err(|_| AppError::InvalidArgument(format!("'{}' is not a page number", text.trim())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_single_pages_and_ranges() {
        assert_eq!(parse_groups("1-3, 5, 8-", 10).unwrap(), vec![1..=3, 5..=5, 8..=10]);
    }

    #[test]
    fn open_start_begins_at_first_page() {
        assert_eq!(parse_groups("-2", 5).unwrap(), vec![1..=2]);
    }

    #[test]
    fn rejects_out_of_bounds_and_reversed() {
        assert!(parse_groups("0", 5).is_err());
        assert!(parse_groups("6", 5).is_err());
        assert!(parse_groups("4-2", 5).is_err());
        assert!(parse_groups("a-b", 5).is_err());
        assert!(parse_groups(" , ", 5).is_err());
    }

    #[test]
    fn parse_pages_defaults_to_all() {
        assert_eq!(parse_pages(None, 3).unwrap(), vec![1, 2, 3]);
        assert_eq!(parse_pages(Some("  "), 2).unwrap(), vec![1, 2]);
        assert_eq!(parse_pages(Some("3,1"), 3).unwrap(), vec![3, 1]);
    }

    #[test]
    fn chunks_with_short_tail() {
        assert_eq!(chunk(7, 3).unwrap(), vec![1..=3, 4..=6, 7..=7]);
        assert!(chunk(3, 0).is_err());
    }
}
