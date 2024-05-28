//! Turns finds into text.

use crate::rules::Rule;

/// Every rule with its evidence and its source.
pub fn rules(known: &[Rule]) -> Vec<String> {
    let mut lines = Vec::new();
    for rule in known {
        lines.push(rule.title.to_string());
        if !rule.names.is_empty() {
            lines.push(format!("  called:   {}", rule.names.join(" or ")));
        }
        lines.extend(rule.needs.iter().map(|need| format!("  needs:    {}", need.text)));
        if rule.days > 0 {
            lines.push(format!("  needs:    unchanged for {} days", rule.days));
        }
        lines.push(format!("  get back: {}", rule.rebuild));
        lines.push(format!("  source:   {}", rule.source));
        lines.push(String::new());
    }
    lines.pop();
    lines
}
