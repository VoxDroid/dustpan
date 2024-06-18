//! Walk through folders and collect what the rules recognise.

use crate::examine::{Answer, Examiner, Find};
use crate::rules::{rules, Rule};

struct Walk<'a> {
    examiner: &'a Examiner,
    rules: Vec<&'static Rule>,
}

fn name_of(path: &str) -> &str {
    path.trim_end_matches('\\').rsplit('\\').next().unwrap_or("")
}

/// Everything below `root` that may go.
pub fn scan(examiner: &Examiner, root: &str) -> Vec<Find> {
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

fn visit(walk: &Walk, path: &str, out: &mut Vec<Find>) {
    let examiner = walk.examiner;
    let Ok(inside) = examiner.disk.list(path) else {
        return;
    };
    let mut fitting = walk
        .rules
        .iter()
        .filter(|rule| rule.fits(name_of(path)))
        .peekable();
    // What a rule is about is not looked into.
    if fitting.peek().is_some() {
        out.extend(fitting.find_map(|rule| match examiner.examine(rule, path) {
            Answer::Find(find) => Some(find),
            Answer::Left(_) => None,
        }));
        return;
    }
    for entry in inside.iter().filter(|e| e.folder) {
        visit(walk, &entry.path, out);
    }
}
