//! The window. It shows what the engine finds, and asks before anything goes.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod computer;
mod view;

use tauri::{WebviewUrl, WebviewWindowBuilder};

fn main() {
    dustpan_core::show_cloud_files();
    tauri::Builder::default()
        .manage(computer::Computer::real())
        .invoke_handler(tauri::generate_handler![commands::scan,])
        .setup(move |app| {
            WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("Dustpan")
                .inner_size(1280.0, 820.0)
                .min_inner_size(960.0, 620.0)
                .center()
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("the window could not be opened");
}
