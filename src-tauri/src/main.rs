//! The window. It shows what the engine finds, and asks before anything goes.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod view;

use tauri::{WebviewUrl, WebviewWindowBuilder};

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![commands::scan,])
        .setup(move |app| {
            WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("Dustpan")
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("the window could not be opened");
}
