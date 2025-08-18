//! What the window can ask for.

use std::collections::HashSet;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use dustpan_core::{
    examine, paths, scan as scan_folder, scan_homes, Answer, Examiner, Guard, Places, RealDisk,
};
use tauri::ipc::Channel;

use crate::view::{Find, ScanEvent};

type Answered<T> = Result<T, String>;

#[tauri::command]
pub fn scan(events: Channel<ScanEvent>) -> Answered<()> {
    look_through(&|event| drop(events.send(event)))
}

pub fn look_through(tell: &dyn Fn(ScanEvent)) -> Answered<()> {
    let places = Places::from_system().map_err(|error| error.to_string())?;
    let home = places.profile.clone();
    let guard = Guard::new(places);
    let examiner = Examiner::new(Arc::new(RealDisk::new()), guard, examine::now());

    // Nothing asks a scan to stop.
    let never = AtomicBool::new(false);
    let mut answers = scan_folder(&examiner, &home, &|_| (), &never).unwrap_or_default();
    answers.extend(scan_homes(&examiner, &|_| (), &never).unwrap_or_default());
    // Both walks can come to the same folder; it counts once.
    let mut seen = HashSet::new();
    let finds = answers
        .into_iter()
        .filter_map(|a| if let Answer::Find(f) = a { Some(f) } else { None });
    let finds = finds.filter(|find| seen.insert(paths::key(&find.path)));
    let finds = (1..).zip(finds).map(|(id, find)| Find::new(id, &find)).collect();
    tell(ScanEvent::Done { finds });
    Ok(())
}
