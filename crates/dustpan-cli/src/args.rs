//! The words after the program name.

use dustpan_core::{ages, sizes};

pub const HELP: &str = "usage: dustpan command ...

  scan [folder ...]  show what could be cleaned; changes nothing
  rules              list what can be cleaned and the evidence it needs
  why <path>         explain why a folder would or would not be offered

scan also takes:
  --min SIZE         smallest size to show (10 MB)
  --older AGE        only what is unchanged for this long: 30d, 6m, 1y
  --each             do not take small things of one kind together";

/// What was typed: the command, the folders and the options.
#[derive(Default)]
pub struct Args {
    pub command: String,
    pub paths: Vec<String>,
    pub min: Option<u64>,
    pub older: u64,
    pub each: bool,
}

pub fn parse(words: &[String]) -> Result<Args, String> {
    let mut words = words.iter();
    let mut args = Args {
        command: words.next().cloned().unwrap_or_default(),
        ..Args::default()
    };
    while let Some(word) = words.next() {
        if args.command != "scan" && ["--min", "--older", "--each"].contains(&word.as_str()) {
            return Err(format!("{} does not take {word}.", args.command));
        }
        match word.as_str() {
            "--min" => {
                let size = words.next().and_then(|value| sizes::read(value));
                args.min = Some(size.ok_or("--min needs a size, such as 100MB")?);
            }
            "--older" => {
                let age = words.next().and_then(|value| ages::read(value));
                args.older = age.ok_or("--older needs an age, such as 30d or 1y")?;
            }
            "--each" => args.each = true,
            other if other.starts_with('-') => return Err(format!("There is no option {other}.")),
            other => args.paths.push(other.to_string()),
        }
    }
    Ok(args)
}
