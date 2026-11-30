//! Turns finds into text.

use std::collections::HashMap;

use serde::{Serialize, Serializer};
use unicode_general_category::{GeneralCategory as Category, get_general_category};

use crate::examine::Find;
use crate::rules::{Level, Rule};
use crate::table::columns;
use crate::{ages, paths, sizes};

const SMALL: u64 = 10 << 20;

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

/// One numbered line: a find, or many small ones of the same kind.
#[derive(Debug, Clone)]
pub struct Row {
    pub finds: Vec<Find>,
}

impl Serialize for Row {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut out = serializer.serialize_struct("Row", 4)?;
        out.serialize_field("rule", self.rule())?;
        out.serialize_field("size", &self.size())?;
        out.serialize_field("changed", &self.changed())?;
        out.serialize_field("finds", &self.finds)?;
        out.end()
    }
}

impl Row {
    pub fn rule(&self) -> &'static Rule {
        self.finds[0].rule
    }

    pub fn size(&self) -> u64 {
        self.finds.iter().map(|find| find.measure.size).sum()
    }

    pub fn changed(&self) -> f64 {
        self.finds
            .iter()
            .map(|find| find.measure.changed)
            .fold(f64::NEG_INFINITY, f64::max)
    }

    /// The path, or how many paths; without `base` when it is inside of that.
    pub fn where_(&self, base: &str) -> String {
        if self.finds.len() == 1 {
            return short(&self.finds[0].path, base);
        }
        let parents: Vec<String> = self.finds.iter().map(|f| paths::parent(&f.path)).collect();
        let top = paths::common(&parents);
        let count = thousands(self.finds.len());
        if !base.is_empty() && paths::key(&top) == paths::key(base) {
            format!("{count} places")
        } else {
            format!("{count} in {}", short(&top, base))
        }
    }
}

/// 12345 -> '12,345'
pub fn thousands(number: usize) -> String {
    let digits = number.to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

pub fn short(path: &str, base: &str) -> String {
    let mut path = path.to_string();
    if !base.is_empty() && paths::within(&path, base) && paths::key(&path) != paths::key(base) {
        let below: String = path.chars().skip(base.chars().count()).collect();
        path = below.trim_start_matches('\\').to_string();
    }
    visible(&path)
}

/// Rows in the order they are shown: safe ones first, then by size.
///
/// Only small things are taken together. Anything bigger should be seen before
/// somebody chooses it.
pub fn rows(finds: Vec<Find>, each: bool) -> Vec<Row> {
    let mut groups: Vec<Vec<Find>> = Vec::new();
    let mut at: HashMap<String, usize> = HashMap::new();
    for find in finds {
        let alone = each || !find.rule.together || find.measure.size >= SMALL;
        let key = if alone {
            find.path.clone()
        } else {
            format!("{}{}", find.rule.key, find.path.chars().next().unwrap_or(' '))
        };
        let n = *at.entry(key).or_insert(groups.len());
        if n == groups.len() {
            groups.push(Vec::new());
        }
        groups[n].push(find);
    }
    let mut out: Vec<Row> = groups
        .into_iter()
        .map(|mut finds| {
            finds.sort_by_cached_key(|f| (std::cmp::Reverse(f.measure.size), f.path.to_lowercase()));
            Row { finds }
        })
        .collect();
    out.sort_by_cached_key(|row| {
        (
            row.rule().level != Level::Safe,
            std::cmp::Reverse(row.size()),
            row.finds[0].path.to_lowercase(),
        )
    });
    out
}

/// The rows under their two headings.
pub fn table(shown: &[Row], now: f64, base: &str, numbers: bool) -> Vec<String> {
    let cells: Vec<[String; 5]> = shown
        .iter()
        .enumerate()
        .map(|(n, row)| {
            [
                if numbers {
                    (n + 1).to_string()
                } else {
                    String::new()
                },
                sizes::show(row.size()),
                row.rule().title.to_string(),
                ages::ago(now - row.changed()),
                row.where_(base),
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
            .filter(|(_, row)| row.rule().level == level)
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

pub fn total<'a>(shown: impl IntoIterator<Item = &'a Row>) -> String {
    sizes::show(shown.into_iter().map(Row::size).sum())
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

/// What was chosen, once more, with names for what was taken together.
pub fn chosen(rows: &[&Row], base: &str) -> Vec<String> {
    let mut lines = Vec::new();
    for row in rows {
        lines.push(format!(
            "  {}  {}  {}",
            sizes::show(row.size()),
            row.rule().title,
            row.where_(base)
        ));
        if row.finds.len() > 1 {
            lines.extend(
                row.finds
                    .iter()
                    .take(3)
                    .map(|f| format!("      {}  {}", sizes::show(f.measure.size), short(&f.path, base))),
            );
            if row.finds.len() > 3 {
                lines.push(format!(
                    "      and {} more; --each lists them all",
                    thousands(row.finds.len() - 3)
                ));
            }
        }
    }
    lines
}
