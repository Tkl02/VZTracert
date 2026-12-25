#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod editor;
mod worker;
use std::sync::Mutex;
use tauri::Manager;

fn main() -> tauri::Result<()> {
    tauri::Builder::default()
        .manage(Mutex::new(editor::Editor::default()))
        .invoke_handler(tauri::generate_handler![editor::editor_v1])
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event
                && !window
                    .state::<Mutex<editor::Editor>>()
                    .try_lock()
                    .is_ok_and(|e| e.discard())
            {
                api.prevent_close();
            }
        })
        .run(tauri::generate_context!())
}
