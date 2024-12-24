//! Understands which numbers somebody chose.

use std::collections::BTreeSet;

use crate::sizes::space;

/// '3 1' -> [1, 3]. An error for anything doubtful.
pub fn pick(text: &str, count: usize) -> Result<Vec<usize>, String> {
    let mut out = BTreeSet::new();
    for word in text.split(space).filter(|w| !w.is_empty()) {
        let number = word
            .parse::<usize>()
            .map_err(|_| format!("not a number: {word}"))?;
        if number < 1 || number > count {
            return Err(format!("not in the list: {word}"));
        }
        out.insert(number);
    }
    Ok(out.into_iter().collect())
}
