//! What the window can ask for.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::AtomicBool;

use dustpan_core::report::{self, Row};
use dustpan_core::{paths, scan as scan_folder, scan_homes, Answer};
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;

use crate::session::Session;
use crate::view::{Find, Overview, ScanEvent};

type Answered<T> = Result<T, String>;

/// Runs something long away from the threads of the window, one job at a time.
async fn away<T: Send + 'static>(
    app: AppHandle,
    work: impl FnOnce(&Session) -> Answered<T> + Send + 'static,
) -> Answered<T> {
    tauri::async_runtime::spawn_blocking(move || {
        let session = app.state::<Session>();
        let _busy = session.start()?;
        work(&session)
    })
    .await
    .map_err(|_| "Something went wrong inside dustpan. Nothing was changed after that.".to_string())?
}

#[tauri::command]
pub fn overview(session: State<Session>) -> Overview {
    Overview {
        version: env!("CARGO_PKG_VERSION"),
        demo: session.computer.demo,
        home: session
            .computer
            .places()
            .map(|p| p.profile.clone())
            .unwrap_or_default(),
        drives: session.computer.drives(),
    }
}

#[tauri::command]
pub async fn scan(app: AppHandle, roots: Vec<String>, events: Channel<ScanEvent>) -> Answered<()> {
    away(app, move |session| {
        look_through(session, roots, &|event| drop(events.send(event)))
    })
    .await
}

pub fn look_through(session: &Session, roots: Vec<String>, tell: &dyn Fn(ScanEvent)) -> Answered<()> {
    let examiner = session.computer.examiner()?;
    let home = roots.is_empty();
    let roots = if home {
        vec![session.computer.places()?.profile.clone()]
    } else {
        roots
    };
    let base = if let [only] = roots.as_slice() {
        only.clone()
    } else {
        String::new()
    };
    session.state().rows.clear();

    // Nothing asks a scan to stop.
    let never = AtomicBool::new(false);
    let mut answers = Vec::new();
    for root in &roots {
        answers.extend(scan_folder(&examiner, root, &|_| (), &never).unwrap_or_default());
    }
    if home {
        answers.extend(scan_homes(&examiner, &|_| (), &never).unwrap_or_default());
    }
    // Folders that somebody named may lie in each other; what is in both counts once.
    let mut seen = HashSet::new();
    let finds = answers
        .into_iter()
        .filter_map(|a| if let Answer::Find(f) = a { Some(f) } else { None });
    let finds = finds.filter(|find| seen.insert(paths::key(&find.path))).collect();
    let rows = report::rows(finds, false);
    let numbered: HashMap<u32, Row> = (1..).zip(rows).collect();
    let mut finds: Vec<Find> = numbered
        .iter()
        .map(|(&id, row)| Find::new(id, row, &base))
        .collect();
    finds.sort_by_key(|f| f.id);
    session.state().rows = numbered;
    tell(ScanEvent::Done { finds });
    Ok(())
}

#[tauri::command]
pub async fn choose_folder(app: AppHandle) -> Answered<Option<String>> {
    let (send, receive) = std::sync::mpsc::channel();
    app.dialog().file().pick_folder(move |folder| {
        let _ = send.send(folder);
    });
    let chosen = tauri::async_runtime::spawn_blocking(move || receive.recv().ok().flatten()).await;
    Ok(chosen.ok().flatten().map(|folder| folder.to_string()))
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;
    use crate::computer::Computer;

    fn scanned() -> (Session, Vec<Find>) {
        let session = Session::new(Computer::made_up(false));
        let finds = scan_again(&session);
        (session, finds)
    }

    fn scan_again(session: &Session) -> Vec<Find> {
        let end = RefCell::new(None);
        look_through(session, Vec::new(), &|event| {
            let ScanEvent::Done { finds, .. } = event;
            *end.borrow_mut() = Some(finds);
        })
        .unwrap();
        end.into_inner().expect("a scan always ends with a list")
    }

    #[test]
    fn the_made_up_computer_shows_every_kind_of_answer() {
        let (_, finds) = scanned();
        let kettle = finds.iter().find(|f| f.name == "kettle").unwrap();
        assert_eq!(
            (kettle.rule, kettle.place.as_str()),
            ("rust-target", "code\\kettle\\target")
        );
        let temp = finds.iter().find(|f| f.parts == 1204).unwrap();
        assert_eq!(temp.name, "1,204 small things");
        assert!(!finds
            .iter()
            .any(|f| f.path.contains("OneDrive") || f.path.contains("old-ledger")));
    }

    #[test]
    fn one_job_at_a_time() {
        let session = Session::new(Computer::made_up(false));
        let busy = session.start().unwrap();
        assert!(session.start().is_err());
        drop(busy);
        assert!(session.start().is_ok());
    }
}
