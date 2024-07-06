//! Walk through folders and collect what the rules recognise.

use crate::disk::{Entry, Link};
use crate::examine::{Answer, Examiner};
use crate::rules::{rules, Rule};

struct Walk<'a> {
    examiner: &'a Examiner,
    rules: Vec<&'static Rule>,
}

fn name_of(path: &str) -> &str {
    path.trim_end_matches('\\').rsplit('\\').next().unwrap_or("")
}

/// Everything below `root` that a rule applies to, as Finds and Lefts.
pub fn scan(examiner: &Examiner, root: &str) -> Vec<Answer> {
    let walk = Walk {
        examiner,
        rules: rules()
            .iter()
            .filter(|rule| rule.home.is_none() && !rule.names.is_empty())
            .collect(),
    };
    let mut out = Vec::new();
    visit(&walk, root, &mut out);
    out
}

fn visit(walk: &Walk, path: &str, out: &mut Vec<Answer>) {
    let examiner = walk.examiner;
    if examiner.guard.closed(path).is_some() {
        return;
    }
    let Ok(inside) = examiner.disk.list(path) else {
        return;
    };
    let mut answers = Vec::new();
    for &rule in &walk.rules {
        if !rule.fits(name_of(path)) {
            continue;
        }
        let answer = examiner.examine(rule, path);
        if let Answer::Find(_) = &answer {
            answers = vec![answer];
            break;
        }
        answers.push(answer);
    }
    if !answers.is_empty() {
        out.extend(answers);
        return;
    }
    let mut below: Vec<&Entry> = inside
        .iter()
        .filter(|e| e.folder && e.link == Link::Plain)
        .collect();
    below.sort_by_cached_key(|e| e.name.to_lowercase());
    for entry in below {
        visit(walk, &entry.path, out);
    }
}
