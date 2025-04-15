//! The arguments, read the way Python's `argparse` reads them.

use dustpan_core::{ages, sizes};

pub const COMMANDS: [&str; 5] = ["scan", "clean", "top", "rules", "why"];

#[derive(Debug, Default)]
pub struct Args {
    pub command: Option<&'static str>,
    pub paths: Vec<String>,
    pub min: Option<u64>,
    pub older: u64,
    pub each: bool,
    pub permanent: bool,
}

/// What to print instead of running anything.
#[derive(Debug)]
pub enum Instead {
    /// Help or the version: standard output, exit 0.
    Show(String),
    /// Standard error, exit 2.
    Wrong(String),
}

const TOP_USAGE: &str = "usage: dustpan [-h] [--version] command ...";
pub const HELP: &str = "usage: dustpan [-h] [--version] command ...

Find what eats a Windows drive, and clean only what you confirm.

positional arguments:
  command
    scan      Show what could be cleaned. Changes nothing.
    clean     Show the same list, let you choose from it, and clean that.
    top       Show what takes the most space in a folder.
    rules     List what can be cleaned, the evidence it needs and the source.
    why       Explain why a folder would or would not be offered.

options:
  -h, --help  show this help message and exit
  --version   show program's version number and exit";

const LOOKS: &str = "positional arguments:
  paths        folders to look in; without any, your own folder with its temp
               files, caches and downloads

options:
  -h, --help   show this help message and exit
  --min SIZE   smallest size to show (10 MB)
  --older AGE  only what is unchanged for this long: 30d, 6m, 1y
  --each       do not take small things of one kind together";

fn usage(command: &str) -> &'static str {
    match command {
        "scan" => "usage: dustpan scan [-h] [--min SIZE] [--older AGE] [--each] [paths ...]",
        "clean" => {
            "usage: dustpan clean [-h] [--min SIZE] [--older AGE] [--each] [--permanent]
                     [paths ...]"
        }
        "top" => "usage: dustpan top [-h] [--min SIZE] [path]",
        "rules" => "usage: dustpan rules [-h]",
        "why" => "usage: dustpan why [-h] path",
        _ => TOP_USAGE,
    }
}

fn help(command: &str) -> String {
    let usage = usage(command);
    match command {
        "scan" => format!("{usage}\n\nShow what could be cleaned. Changes nothing.\n\n{LOOKS}"),
        "clean" => format!(
            "{usage}\n\nShow the same list, let you choose from it, and clean that.\n\n{LOOKS}
  --permanent  delete for good instead of recycling; only for what is marked
               safe"
        ),
        "top" => format!(
            "{usage}\n\nShow what takes the most space in a folder.\n\npositional arguments:\n  path\n
options:\n  -h, --help  show this help message and exit
  --min SIZE  smallest size to show (a fiftieth of the whole)"
        ),
        "rules" => format!(
            "{usage}\n\nList what can be cleaned, the evidence it needs and the source.\n
options:\n  -h, --help  show this help message and exit"
        ),
        _ => format!(
            "{usage}\n\nExplain why a folder would or would not be offered.\n
positional arguments:\n  path\n\noptions:\n  -h, --help  show this help message and exit"
        ),
    }
}

fn options(command: Option<&str>) -> &'static [&'static str] {
    match command {
        None => &["--help", "--version"],
        Some("scan") => &["--help", "--min", "--older", "--each"],
        Some("clean") => &["--help", "--min", "--older", "--each", "--permanent"],
        Some("top") => &["--help", "--min"],
        Some(_) => &["--help"],
    }
}

fn wrong(command: Option<&str>, text: &str) -> Instead {
    let program = command.map_or_else(|| "dustpan".to_string(), |c| format!("dustpan {c}"));
    Instead::Wrong(format!(
        "{}\n{program}: error: {text}",
        usage(command.unwrap_or(""))
    ))
}

/// A word that starts like an option. What starts like a negative number is not one.
fn optional(word: &str) -> bool {
    let Some(rest) = word.strip_prefix('-').filter(|rest| !rest.is_empty()) else {
        return false;
    };
    let rest = rest.strip_prefix('.').unwrap_or(rest);
    !rest.starts_with(|c: char| c.is_ascii_digit())
}

pub fn parse(words: &[String]) -> Result<Args, Instead> {
    let mut args = Args::default();
    let mut unknown: Vec<&str> = Vec::new();
    let mut at = 0;
    let mut plain = false; // after `--`
    let mut paths_done = false;
    while at < words.len() {
        let word = words[at].as_str();
        at += 1;
        if !plain && word == "--" && args.command.is_some() {
            plain = true;
            continue;
        }
        if !plain && (optional(word) && word != "--" || word == "--") {
            paths_done |= !args.paths.is_empty();
            let (name, value) = match word.split_once('=') {
                Some((name, value)) if name.starts_with("--") => (name, Some(value)),
                _ => (word, None),
            };
            let known = options(args.command);
            let name = if name == "-h" {
                "--help"
            } else if name.len() > 2 && name.starts_with("--") {
                let fits: Vec<&str> = known.iter().copied().filter(|o| o.starts_with(name)).collect();
                match fits[..] {
                    _ if known.contains(&name) => name,
                    [one] => one,
                    [] => "",
                    _ => {
                        let all = fits.join(", ");
                        return Err(wrong(
                            args.command,
                            &format!("ambiguous option: {name} could match {all}"),
                        ));
                    }
                }
            } else {
                ""
            };
            if name.is_empty() {
                unknown.push(word);
                continue;
            }
            if let ("--help" | "--version" | "--each" | "--permanent", Some(value)) = (name, value) {
                let shown = if name == "--help" { "-h/--help" } else { name };
                return Err(wrong(
                    args.command,
                    &format!("argument {shown}: ignored explicit argument '{value}'"),
                ));
            }
            match name {
                "--help" => {
                    return Err(Instead::Show(args.command.map_or_else(|| HELP.into(), help)));
                }
                "--version" => return Err(Instead::Show(dustpan_core::VERSION.into())),
                "--each" => args.each = true,
                "--permanent" => args.permanent = true,
                _ => {
                    let value = match value {
                        Some(value) => value,
                        None => {
                            let next = words.get(at).filter(|w| !optional(w));
                            let Some(next) = next else {
                                let text = format!("argument {name}: expected one argument");
                                return Err(wrong(args.command, &text));
                            };
                            at += 1;
                            next
                        }
                    };
                    let bad =
                        |what: &str| wrong(args.command, &format!("argument {name}: not {what}: '{value}'"));
                    if name == "--min" {
                        args.min = Some(sizes::read(value).ok_or_else(|| bad("a size"))?);
                    } else {
                        args.older = ages::read(value).ok_or_else(|| bad("an age"))?;
                    }
                }
            }
            continue;
        }
        let Some(command) = args.command else {
            let Some(command) = COMMANDS.into_iter().find(|&c| c == word) else {
                let choices = COMMANDS.join(", ");
                let text = format!("argument command: invalid choice: '{word}' (choose from {choices})");
                return Err(wrong(None, &text));
            };
            args.command = Some(command);
            continue;
        };
        let room = match command {
            "scan" | "clean" => !paths_done,
            "top" | "why" => args.paths.is_empty(),
            _ => false,
        };
        if room {
            args.paths.push(word.to_string())
        } else {
            unknown.push(word)
        }
    }
    if args.command == Some("why") && args.paths.is_empty() {
        return Err(wrong(args.command, "the following arguments are required: path"));
    }
    if !unknown.is_empty() {
        return Err(wrong(
            None,
            &format!("unrecognized arguments: {}", unknown.join(" ")),
        ));
    }
    Ok(args)
}
