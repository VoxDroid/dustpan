//! What the window can ask for.

use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use dustpan_core::{examine, scan as scan_folder, Answer, Examiner, Guard, Places, RealDisk};

use crate::view::Find;

type Answered<T> = Result<T, String>;

#[tauri::command]
pub fn scan() -> Answered<Vec<Find>> {
    let places = Places::from_system().map_err(|error| error.to_string())?;
    let home = places.profile.clone();
    let guard = Guard::new(places);
    let examiner = Examiner::new(Arc::new(RealDisk::new()), guard, examine::now());

    // Nothing asks a scan to stop.
    let never = AtomicBool::new(false);
    let answers = scan_folder(&examiner, &home, &|_| (), &never).unwrap_or_default();
    let finds = answers
        .into_iter()
        .filter_map(|a| if let Answer::Find(f) = a { Some(f) } else { None });
    let finds = (1..).zip(finds).map(|(id, find)| Find::new(id, &find)).collect();
    Ok(finds)
}
