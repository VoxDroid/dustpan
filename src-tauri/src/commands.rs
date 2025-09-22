//! What the window can ask for.

use std::collections::HashSet;
use std::sync::atomic::AtomicBool;

use dustpan_core::{paths, scan as scan_folder, scan_homes, Answer};
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager, State};

use crate::computer::Computer;
use crate::view::{Find, Overview, ScanEvent};

type Answered<T> = Result<T, String>;

/// Runs something long away from the threads of the window.
async fn away<T: Send + 'static>(
    app: AppHandle,
    work: impl FnOnce(&Computer) -> Answered<T> + Send + 'static,
) -> Answered<T> {
    tauri::async_runtime::spawn_blocking(move || work(&app.state::<Computer>()))
        .await
        .map_err(|_| "Something went wrong inside dustpan. Nothing was changed after that.".to_string())?
}

#[tauri::command]
pub fn overview(computer: State<Computer>) -> Overview {
    Overview {
        version: env!("CARGO_PKG_VERSION"),
        demo: computer.demo,
        home: computer.places().map(|p| p.profile.clone()).unwrap_or_default(),
        drives: computer.drives(),
    }
}

#[tauri::command]
pub async fn scan(app: AppHandle, events: Channel<ScanEvent>) -> Answered<()> {
    away(app, move |computer| {
        look_through(computer, &|event| drop(events.send(event)))
    })
    .await
}

pub fn look_through(computer: &Computer, tell: &dyn Fn(ScanEvent)) -> Answered<()> {
    let examiner = computer.examiner()?;
    let home = computer.places()?.profile.clone();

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

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    fn scanned() -> Vec<Find> {
        let end = RefCell::new(None);
        look_through(&Computer::made_up(false), &|event| {
            let ScanEvent::Done { finds, .. } = event;
            *end.borrow_mut() = Some(finds);
        })
        .unwrap();
        end.into_inner().expect("a scan always ends with a list")
    }

    #[test]
    fn the_made_up_computer_shows_every_kind_of_answer() {
        let finds = scanned();
        let kettle = finds
            .iter()
            .find(|f| f.path.ends_with("code\\kettle\\target"))
            .unwrap();
        assert_eq!(kettle.rule, "rust-target");
        assert!(!finds
            .iter()
            .any(|f| f.path.contains("OneDrive") || f.path.contains("old-ledger")));
    }
}
