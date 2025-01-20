//! Understands which numbers somebody chose.

use std::collections::BTreeSet;

use crate::sizes::space;

/// '1 3-5' -> [1, 3, 4, 5]. An error for anything doubtful.
pub fn pick(text: &str, count: usize) -> Result<Vec<usize>, String> {
    let mut out = BTreeSet::new();
    let text = text.replace(',', " ");
    for word in text.split(space).filter(|w| !w.is_empty()) {
        let (first, last) = match word.split_once('-') {
            Some((first, last)) => (first, Some(last)),
            None => (word, None),
        };
        let number = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
        if !number(first) || last.is_some_and(|last| !number(last)) {
            return Err(format!("not a number: {word}"));
        }
        let read = |text: &str| text.parse::<usize>().unwrap_or(usize::MAX);
        let low = read(first);
        let high = last.map_or(low, read);
        if !(1 <= low && low <= high && high <= count) {
            return Err(format!("not in the list: {word}"));
        }
        out.extend(low..=high);
    }
    Ok(out.into_iter().collect())
}
