//! Turns finds into text.

use unicode_general_category::{get_general_category, GeneralCategory as Category};

use crate::examine::Find;
use crate::rules::{Level, Rule};
use crate::table::columns;
use crate::{ages, paths, sizes};

fn printable(c: char) -> bool {
    c == ' '
        || !matches!(
            get_general_category(c),
            Category::Control
                | Category::Format
                | Category::Surrogate
                | Category::PrivateUse
                | Category::Unassigned
                | Category::LineSeparator
                | Category::ParagraphSeparator
                | Category::SpaceSeparator
        )
}

/// Show characters that hide or turn text around as codes.
pub fn visible(text: &str) -> String {
    text.chars()
        .map(|c| {
            if printable(c) {
                c.to_string()
            } else {
                format!("\\u{:04x}", u32::from(c))
            }
        })
        .collect()
}

pub fn short(path: &str, base: &str) -> String {
    let mut path = path.to_string();
    if !base.is_empty() && paths::within(&path, base) && paths::key(&path) != paths::key(base) {
        let below: String = path.chars().skip(base.chars().count()).collect();
        path = below.trim_start_matches('\\').to_string();
    }
    visible(&path)
}

/// Safe ones first, then by size.
pub fn sort(finds: &mut [Find]) {
    finds.sort_by_cached_key(|find| {
        (
            find.rule.level != Level::Safe,
            std::cmp::Reverse(find.measure.size),
            find.path.to_lowercase(),
        )
    });
}

/// The finds under their two headings.
pub fn table(shown: &[Find], now: f64, base: &str, numbers: bool) -> Vec<String> {
    let cells: Vec<[String; 5]> = shown
        .iter()
        .enumerate()
        .map(|(n, find)| {
            [
                if numbers {
                    (n + 1).to_string()
                } else {
                    String::new()
                },
                sizes::show(find.measure.size),
                find.rule.title.to_string(),
                ages::ago(now - find.measure.changed),
                short(&find.path, base),
            ]
        })
        .collect();
    let lines = columns(&cells, &[0, 1]);
    let mut out = Vec::new();
    for (level, heading) in [
        (
            Level::Safe,
            "Safe to clean, the tool that made it makes it again:",
        ),
        (Level::Check, "Have a look first, only you know if you need it:"),
    ] {
        let these: Vec<&String> = lines
            .iter()
            .zip(shown)
            .filter(|(_, find)| find.rule.level == level)
            .map(|(l, _)| l)
            .collect();
        if !these.is_empty() {
            out.push(heading.to_string());
            out.extend(these.into_iter().cloned());
            out.push(String::new());
        }
    }
    out.pop();
    out
}

pub fn total(shown: &[Find]) -> String {
    sizes::show(shown.iter().map(|find| find.measure.size).sum())
}

/// Every rule with its evidence and its source.
pub fn rules(known: &[Rule]) -> Vec<String> {
    let mut lines = Vec::new();
    for rule in known {
        let look = if rule.level == Level::Safe {
            ""
        } else {
            " (look first)"
        };
        lines.push(format!("{}{look}", rule.title));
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
