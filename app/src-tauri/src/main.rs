//! The Prism Power desktop app: a window around the React interface, with one door to the core. Nothing here decides
//! anything, and nothing here uses the network.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde_json::Value;

/// Runs one core command. Async, so a long calculation never freezes the window.
#[tauri::command]
async fn call(cmd: String, args: Value) -> Result<Value, Value> {
    prism_power_core::call(&cmd, args)
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![call])
        .run(tauri::generate_context!())
        .expect("the Prism Power window could not start");
}
