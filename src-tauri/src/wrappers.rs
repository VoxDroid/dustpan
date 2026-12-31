//! The commands as the window calls them, on a window that is not there.
//!
//! Nothing here may reach the real disk, a dialog, Explorer or a browser. So every
//! computer is the made-up one; where a test needs one that claims to be real, only
//! that claim changes and the disk under it stays made up.

use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};
use tauri::async_runtime::block_on;
use tauri::ipc::{CallbackFn, Channel, InvokeBody, InvokeResponseBody};
use tauri::test::{INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder, mock_context, noop_assets};
use tauri::webview::InvokeRequest;
use tauri::{App, AppHandle, Listener, Manager, State};

use super::{app, asked_for, commands, held_open};
use crate::computer::Computer;
use crate::session::Session;

fn started(computer: Computer) -> App<MockRuntime> {
    let mut app = app(mock_builder(), computer, None)
        .build(mock_context(noop_assets()))
        .expect("a window that is not there can always be opened");
    // The only way to have the setup run on a window that is not there.
    #[allow(deprecated)]
    app.run_iteration(|_, _| {});
    app
}

fn made_up() -> App<MockRuntime> {
    started(Computer::made_up(false))
}

/// Made up all the way down, but saying it is not.
fn claims_to_be_real() -> App<MockRuntime> {
    let mut computer = Computer::made_up(false);
    computer.demo = false;
    started(computer)
}

fn handle(app: &App<MockRuntime>) -> AppHandle<MockRuntime> {
    app.handle().clone()
}

fn session(app: &App<MockRuntime>) -> State<'_, Session> {
    app.state::<Session>()
}

/// A channel to the page that keeps what was sent.
fn page<T>() -> (Channel<T>, Arc<Mutex<Vec<String>>>) {
    let sent = Arc::new(Mutex::new(Vec::new()));
    let keep = sent.clone();
    let channel = Channel::new(move |body| {
        if let InvokeResponseBody::Json(json) = body {
            keep.lock().unwrap().push(json);
        }
        Ok(())
    });
    (channel, sent)
}

fn scanned(app: &App<MockRuntime>) -> Vec<u32> {
    let (events, sent) = page();
    block_on(commands::scan(handle(app), 1, Vec::new(), events)).unwrap();
    assert!(sent.lock().unwrap().last().unwrap().contains("\"done\""));
    let mut ids: Vec<u32> = session(app).state().rows.keys().copied().collect();
    ids.sort_unstable();
    ids
}

#[test]
fn the_page_is_greeted_and_its_window_is_there() {
    let app = made_up();
    let window = app.get_webview_window("main").expect("setup makes the window");
    let overview = commands::overview(window, session(&app));
    assert!(overview.demo && !overview.admin);
    assert!(!overview.home.is_empty() && !overview.drives.is_empty());
}

#[test]
fn a_scan_a_review_and_a_cleaning_go_through_the_commands() {
    let app = made_up();
    let ids = scanned(&app);
    let names = commands::names(session(&app), ids[0]).unwrap();
    assert!(!names.is_empty());
    assert!(commands::names(session(&app), u32::MAX).is_err());

    let review = block_on(commands::review(handle(&app), 2, vec![ids[0]], false)).unwrap();
    let (events, sent) = page();
    block_on(commands::clean(
        handle(&app),
        3,
        review.token,
        vec![ids[0]],
        false,
        events,
    ))
    .unwrap();
    assert!(sent.lock().unwrap().last().unwrap().contains("\"done\""));
}

#[test]
fn folders_are_measured_and_opened_through_the_commands() {
    let app = made_up();
    let home = session(&app).computer.places().unwrap().profile.clone();
    assert!(commands::folder(session(&app), home.clone()).is_err());
    let (events, _) = page();
    let top = block_on(commands::explore(handle(&app), 1, home.clone(), events)).unwrap();
    assert!(top.size > 0);
    assert_eq!(commands::folder(session(&app), home).unwrap().size, top.size);

    commands::stop(session(&app), 2);
    let (events, _) = page();
    let stopped = block_on(commands::explore(handle(&app), 2, top.path, events));
    assert_eq!(
        stopped.unwrap_err(),
        "You stopped it, so there is nothing to show."
    );
}

#[test]
fn nothing_outside_is_opened_for_a_made_up_computer_or_an_unknown_page() {
    let app = made_up();
    let ids = scanned(&app);
    let shown = commands::reveal(session(&app), ids[0]);
    assert_eq!(
        shown.unwrap_err(),
        "This computer is made up, so Explorer cannot show it."
    );
    assert!(commands::reveal(session(&app), u32::MAX).is_err());
    assert!(commands::open_bin(session(&app)).is_err());
    let page = commands::open_source(handle(&app), "https://example.invalid/".into());
    assert_eq!(page.unwrap_err(), "This is not a page that dustpan knows.");
    let folder = block_on(commands::choose_folder(handle(&app), session(&app))).unwrap();
    assert!(folder.unwrap().ends_with("\\code"));
}

#[test]
fn a_folder_that_has_gone_is_not_shown() {
    let app = claims_to_be_real();
    let ids = scanned(&app);
    // A place that certainly is not there, so the shell finds nothing and opens nothing.
    let nowhere = std::env::temp_dir().join(format!("dustpan-nowhere-{}", crate::session::token()));
    let nowhere = nowhere.join("gone").to_string_lossy().into_owned();
    session(&app).state().rows.get_mut(&ids[0]).unwrap().finds[0].path = nowhere;
    assert!(commands::reveal(session(&app), ids[0]).is_err());
}

#[test]
fn closing_waits_for_a_cleaning_and_says_so() {
    let app = made_up();
    let window = app.get_webview_window("main").unwrap();
    let heard = Arc::new(Mutex::new(Vec::new()));
    let keep = heard.clone();
    app.listen_any("closing", move |event| {
        keep.lock().unwrap().push(event.payload().to_string());
    });

    session(&app).begin(1, true).unwrap();
    let busy_session = session(&app);
    let busy = busy_session.busy();
    assert!(held_open(&window));
    drop(busy);
    assert!(!held_open(&window));
    assert_eq!(*heard.lock().unwrap(), ["true"]);
}

/// The window was closed while a job ran. A cleaning that could not do its work keeps
/// the window, so that what happened can be read.
#[test]
fn a_window_closed_during_a_bad_cleaning_stays() {
    let app = made_up();
    let ids = scanned(&app);
    block_on(commands::review(handle(&app), 2, vec![ids[0]], false)).unwrap();
    let heard = Arc::new(Mutex::new(Vec::new()));
    let keep = heard.clone();
    app.listen_any("closing", move |event| {
        keep.lock().unwrap().push(event.payload().to_string());
    });
    // Closed just before the first line is reported.
    let closer = handle(&app);
    let events = Channel::new(move |_| {
        closer.state::<Session>().close();
        closer.state::<Session>().trouble.store(true, Ordering::SeqCst);
        Ok(())
    });
    let token = session(&app).state().pending.as_ref().unwrap().token.clone();
    block_on(commands::clean(
        handle(&app),
        3,
        token,
        vec![ids[0]],
        false,
        events,
    ))
    .unwrap();
    assert!(!session(&app).closing());
    assert_eq!(*heard.lock().unwrap(), ["false"]);
}

/// Without a cleaning there is nothing to stay for. The window that is not there cannot
/// exit, which is how the attempt shows.
#[test]
fn a_window_closed_during_a_scan_goes() {
    let app = made_up();
    let closer = handle(&app);
    let events = Channel::new(move |_| {
        closer.state::<Session>().close();
        Ok(())
    });
    let answer = block_on(commands::scan(handle(&app), 1, Vec::new(), events));
    assert!(
        answer
            .unwrap_err()
            .starts_with("Something went wrong inside dustpan.")
    );
    let again = block_on(commands::review(handle(&app), 2, Vec::new(), false));
    assert_eq!(again.unwrap_err(), "The window is closing.");
}

#[test]
fn a_word_nobody_knows_never_opens_the_real_computer() {
    let words = |line: &[&str]| line.iter().map(ToString::to_string).collect::<Vec<_>>();
    let (computer, unknown) = asked_for(&words(&["--demo", "--slwo"]));
    assert!(computer.demo);
    assert_eq!(unknown.as_deref(), Some("--slwo"));
    let (computer, unknown) = asked_for(&words(&["--slow", "--demo"]));
    assert!(computer.demo && unknown.is_none());
    // Only looked at: who the drives are changes nothing on them.
    let (computer, unknown) = asked_for(&words(&[]));
    assert!(!computer.demo && unknown.is_none());
    assert!(computer.drives().iter().all(|drive| drive.total >= drive.free));
}

/// Asks the way the page does: by name, with the arguments as the page spells them.
fn ask(app: &App<MockRuntime>, command: &str, arguments: Value) -> Result<Value, Value> {
    let window = app.get_webview_window("main").unwrap();
    let request = InvokeRequest {
        cmd: command.into(),
        callback: CallbackFn(0),
        error: CallbackFn(1),
        url: "http://tauri.localhost".parse().unwrap(),
        body: InvokeBody::Json(arguments),
        headers: Default::default(),
        invoke_key: INVOKE_KEY.to_string(),
    };
    get_ipc_response(&window, request).map(|body| body.deserialize::<Value>().unwrap())
}

#[test]
fn every_command_answers_the_page_by_its_name() {
    let app = made_up();
    let channel = "__CHANNEL__:7";
    let home = ask(&app, "overview", json!({})).unwrap()["home"].clone();
    ask(&app, "scan", json!({ "job": 1, "roots": [], "events": channel })).unwrap();
    let id = *session(&app).state().rows.keys().min().unwrap();
    assert!(ask(&app, "names", json!({ "id": id })).unwrap().is_array());
    let review = ask(
        &app,
        "review",
        json!({ "job": 2, "ids": [id], "permanent": false }),
    )
    .unwrap();
    ask(
        &app,
        "clean",
        json!({ "job": 3, "token": review["token"], "ids": [id], "permanent": false, "events": channel }),
    )
    .unwrap();
    ask(
        &app,
        "explore",
        json!({ "job": 4, "root": home, "events": channel }),
    )
    .unwrap();
    assert!(ask(&app, "folder", json!({ "path": home })).is_ok());
    assert!(ask(&app, "stop", json!({ "job": 4 })).is_ok());
    // The made-up computer opens nothing.
    assert!(ask(&app, "reveal", json!({ "id": id })).is_err());
    assert!(ask(&app, "open_bin", json!({})).is_err());
    assert!(ask(&app, "open_source", json!({ "url": "https://example.invalid/" })).is_err());
    assert!(ask(&app, "choose_folder", json!({})).unwrap().is_string());
    assert!(ask(&app, "format_the_drive", json!({})).is_err());
}

#[test]
fn the_slow_made_up_computer_takes_its_time() {
    let computer = Computer::made_up(true);
    let home = computer.places().unwrap().profile.clone();
    let started = std::time::Instant::now();
    computer.disk.list(&home).unwrap();
    assert!(started.elapsed() >= std::time::Duration::from_millis(40));
}
