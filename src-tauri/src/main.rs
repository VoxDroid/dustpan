//! The window. It shows what the engine finds, and asks before anything goes.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod computer;
mod demo;
mod session;
mod view;

use tauri::{Builder, Emitter, Manager, Runtime, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_dialog::DialogExt;

fn main() {
    dustpan_core::show_cloud_files();
    let words: Vec<String> = std::env::args().skip(1).collect();
    let (computer, unknown) = asked_for(&words);
    app(tauri::Builder::default(), computer, unknown)
        .run(tauri::generate_context!())
        .expect("the window could not be opened");
}

/// The computer that the words on the command line ask for, and the first word nobody knows.
fn asked_for(words: &[String]) -> (computer::Computer, Option<String>) {
    // A slip in `--demo` must not open the real computer.
    let unknown = words
        .iter()
        .find(|word| !["--demo", "--slow"].contains(&word.as_str()))
        .cloned();
    let asked = |wanted: &str| words.iter().any(|word| word == wanted);
    let computer = if unknown.is_some() || asked("--demo") {
        computer::Computer::made_up(asked("--slow"))
    } else {
        computer::Computer::real()
    };
    (computer, unknown)
}

/// True when the window has to stay open for now, and has been told why.
fn held_open<R: Runtime>(window: &(impl Manager<R> + Emitter<R>)) -> bool {
    let held = !window.state::<session::Session>().close();
    if held {
        let _ = window.emit("closing", true);
    }
    held
}

/// Everything the window is made of, on whatever runs it.
fn app<R: Runtime>(builder: Builder<R>, computer: computer::Computer, unknown: Option<String>) -> Builder<R> {
    let title = if computer.demo {
        "Dustpan, made-up computer"
    } else {
        "Dustpan"
    };

    builder
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(session::Session::new(computer))
        .invoke_handler(tauri::generate_handler![
            commands::overview,
            commands::scan,
            commands::explore,
            commands::folder,
            commands::review,
            commands::clean,
            commands::stop,
            commands::names,
            commands::reveal,
            commands::open_bin,
            commands::open_source,
            commands::choose_folder,
        ])
        .on_window_event(|window, event| {
            // A cleaning is never cut off in the middle of a folder.
            if let WindowEvent::CloseRequested { api, .. } = event
                && held_open(window)
            {
                api.prevent_close();
            }
        })
        .setup(move |app| {
            if let Some(word) = unknown {
                let handle = app.handle().clone();
                app.dialog()
                    .message(format!(
                        "Dustpan does not know \"{word}\". It only takes --demo and --slow."
                    ))
                    .title("Dustpan")
                    .show(move |_| handle.exit(2));
                return Ok(());
            }
            // Hidden until the page has something to show; `overview` brings it up.
            WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title(title)
                .inner_size(1280.0, 820.0)
                .min_inner_size(960.0, 620.0)
                .center()
                .decorations(false)
                .visible(false)
                .build()?;
            Ok(())
        })
}

#[cfg(test)]
mod wrappers;
