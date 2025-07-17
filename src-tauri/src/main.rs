//! The window. It shows what the engine finds, and asks before anything goes.

mod commands;

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![commands::scan,])
        .run(tauri::generate_context!())
        .expect("the window could not be opened");
}
