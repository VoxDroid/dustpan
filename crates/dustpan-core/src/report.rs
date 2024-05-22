//! Turns finds into text.

use crate::rules::Rule;

/// Every rule with its evidence and its source.
pub fn rules(known: &[Rule]) -> Vec<String> {
    let mut lines = Vec::new();
    for rule in known {
        lines.push(rule.title.to_string());
        lines.push(format!("  source:   {}", rule.source));
        lines.push(String::new());
    }
    lines.pop();
    lines
}
