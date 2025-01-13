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
        let read = |text: &str| text.parse::<usize>().map_err(|_| format!("not a number: {word}"));
        let low = read(first)?;
        let high = match last {
            Some(last) => read(last)?,
            None => low,
        };
        if low < 1 || high > count {
            return Err(format!("not in the list: {word}"));
        }
        out.extend(low..=high);
    }
    Ok(out.into_iter().collect())
}
