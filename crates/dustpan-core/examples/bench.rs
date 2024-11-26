//! Times a scan of your own folder, and the tree that `top` makes of it. It only
//! reads, and prints counts, bytes and seconds, never a path.
//!
//! cargo run --release -p dustpan-core --example bench

use std::cell::Cell;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Instant;

use dustpan_core::examine::now;
use dustpan_core::{biggest, scan, scan_homes, Answer, Examiner, Guard, Places, Progress, RealDisk};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let places = Places::from_system()?;
    let profile = places.profile.clone();
    let disk = Arc::new(RealDisk::new());
    let examiner = Examiner::new(disk.clone(), Guard::new(places), now());
    let cancel = AtomicBool::new(false);
    let seen = Cell::new((0, 0));
    let progress = |p: Progress| {
        if let Progress::Counts(counts) = p {
            seen.set((counts.folders, counts.files));
        }
    };

    let start = Instant::now();
    let mut answers = scan(&examiner, &profile, &progress, &cancel)?;
    let below = seen.get();
    let walked = start.elapsed().as_secs_f64();
    answers.extend(scan_homes(&examiner, &progress, &cancel)?);
    let all = start.elapsed().as_secs_f64();
    let finds: Vec<_> = answers.iter().filter_map(Answer::find).collect();
    println!(
        "scan: {} finds, {} bytes, {} stay; {} folders and {} files read; {walked:.1} s walk, {all:.1} s in all",
        finds.len(),
        finds.iter().map(|f| f.measure.size).sum::<u64>(),
        answers.len() - finds.len(),
        below.0,
        below.1,
    );

    let start = Instant::now();
    let tree = biggest::tree(&*disk, &profile, &progress, &cancel)?;
    let all = start.elapsed().as_secs_f64();
    let top = tree.node(biggest::Tree::ROOT).ok_or("no tree")?;
    let (folders, files) = seen.get();
    println!(
        "top:  {} bytes; {folders} folders and {files} files read; {all:.1} s",
        top.size
    );
    Ok(())
}
