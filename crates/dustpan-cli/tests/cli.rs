//! The command line, run as the program runs it.

use dustpan_cli::run;

/// The exit code and what was printed.
fn dustpan(words: &[&str]) -> (u8, String) {
    let words: Vec<String> = words.iter().map(ToString::to_string).collect();
    let mut out = Vec::new();
    let code = run(&words, &mut out);
    (code, String::from_utf8(out).unwrap())
}

#[test]
fn help_and_rules() {
    assert!(dustpan(&[]).1.contains("rules"));
    let (code, text) = dustpan(&["rules"]);
    assert!(code == 0 && text.contains("Rust build"), "{text}");
}
