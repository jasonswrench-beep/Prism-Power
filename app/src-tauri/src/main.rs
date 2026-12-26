//! The Prism Power desktop app: a window around the React interface, with one door to the core. Nothing here decides
//! anything, and nothing here uses the network: a link in the help opens in the person's own browser. Files are saved and
//! opened in `files.rs`.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod files;

use serde_json::Value;

/// Runs one core command. Async, so a long calculation never freezes the window.
#[tauri::command]
async fn call(cmd: String, args: Value) -> Result<Value, Value> {
    prism_power_core::call(&cmd, args)
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(files::Current::default())
        .invoke_handler(tauri::generate_handler![call, files::save_export, files::save_work, files::open_work, files::opened_with, files::forget_work])
        .run(tauri::generate_context!())
        .expect("the Prism Power window could not start");
}
