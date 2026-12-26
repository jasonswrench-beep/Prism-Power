//! Saving and opening files. The person picks every place in the system's own window, and only this side ever sees a
//! path, so the interface can't read or write anything they didn't choose.

use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::State;
use tauri_plugin_dialog::DialogExt;

const EXTENSION: &str = "prismpower";
/// Far more than any plan or batch table needs.
const LARGEST: u64 = 20_000_000;

/// The file that Save writes to.
#[derive(Default)]
pub struct Current(Mutex<Option<PathBuf>>);

impl Current {
    fn get(&self) -> Option<PathBuf> {
        self.0.lock().expect("the current file").clone()
    }
    fn set(&self, path: Option<PathBuf>) {
        *self.0.lock().expect("the current file") = path;
    }
}

#[derive(Serialize)]
pub struct Opened {
    name: String,
    text: String,
}

fn name(path: &Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// Writes beside the file first, so that a full disk or a crash can't leave half a file in its place.
fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut beside = path.as_os_str().to_owned();
    beside.push(".saving");
    let beside = PathBuf::from(beside);
    std::fs::write(&beside, bytes).and_then(|()| std::fs::rename(&beside, path)).map_err(|e| {
        let _ = std::fs::remove_file(&beside);
        format!("{} couldn't be saved: {e}", name(path))
    })
}

fn read(path: &Path) -> Result<Opened, String> {
    let failed = |why: String| format!("{} couldn't be opened: {why}", name(path));
    let size = std::fs::metadata(path).map_err(|e| failed(e.to_string()))?.len();
    if size > LARGEST {
        return Err(failed("it is too large to be a Prism Power file.".into()));
    }
    let text = std::fs::read_to_string(path).map_err(|e| failed(e.to_string()))?;
    Ok(Opened { name: name(path), text })
}

/// Asks where to save. `None` when the person cancels.
fn ask(window: &tauri::Window, suggested: &str, extension: &str) -> Option<PathBuf> {
    let kind = if extension == EXTENSION { "Prism Power file".to_owned() } else { format!("{} file", extension.to_uppercase()) };
    let picked = window.dialog().file().set_parent(window).set_file_name(suggested).add_filter(kind, &[extension]).blocking_save_file()?;
    let path = picked.into_path().ok()?;
    Some(if path.extension().is_none() { path.with_extension(extension) } else { path })
}

/// Saves a plot, table or script. False when the person cancels.
#[tauri::command]
pub async fn save_export(window: tauri::Window, name: String, bytes: Vec<u8>) -> Result<bool, String> {
    let extension = name.rsplit_once('.').map_or("", |(_, e)| e);
    if !["png", "svg", "pdf", "csv", "R"].contains(&extension) {
        return Err("Prism Power doesn't save that kind of file.".into());
    }
    match ask(&window, &name, extension) {
        Some(path) => write(&path, &bytes).map(|()| true),
        None => Ok(false),
    }
}

/// Saves the work and gives the file's name, or `None` when the person cancels.
#[tauri::command]
pub async fn save_work(window: tauri::Window, current: State<'_, Current>, text: String, elsewhere: bool) -> Result<Option<String>, String> {
    let known = current.get();
    let suggested = known.as_deref().map_or_else(|| format!("Plan.{EXTENSION}"), name);
    let Some(path) = known.filter(|_| !elsewhere).or_else(|| ask(&window, &suggested, EXTENSION)) else {
        return Ok(None);
    };
    write(&path, text.as_bytes())?;
    let saved = name(&path);
    current.set(Some(path));
    Ok(Some(saved))
}

/// Asks for a file and reads it. `None` when the person cancels.
#[tauri::command]
pub async fn open_work(window: tauri::Window, current: State<'_, Current>) -> Result<Option<Opened>, String> {
    let picked = window.dialog().file().set_parent(&window).add_filter("Prism Power file", &[EXTENSION]).blocking_pick_file();
    let Some(path) = picked.and_then(|p| p.into_path().ok()) else {
        return Ok(None);
    };
    let opened = read(&path)?;
    current.set(Some(path));
    Ok(Some(opened))
}

/// The file the app was started with, when one was double-clicked.
#[tauri::command]
pub async fn opened_with(current: State<'_, Current>) -> Result<Option<Opened>, String> {
    let Some(path) = std::env::args_os().nth(1).map(PathBuf::from).filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case(EXTENSION))) else {
        return Ok(None);
    };
    let opened = read(&path)?;
    current.set(Some(path));
    Ok(Some(opened))
}

/// The next Save asks where.
#[tauri::command]
pub async fn forget_work(current: State<'_, Current>) -> Result<(), String> {
    current.set(None);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_are_replaced_whole_and_come_back_the_same() {
        let folder = std::env::temp_dir().join(format!("prism-power-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("Étude 1.prismpower");
        write(&path, b"first, and longer").unwrap();
        write(&path, "second – é".as_bytes()).unwrap();
        let opened = read(&path).unwrap();
        assert_eq!((opened.name.as_str(), opened.text.as_str()), ("Étude 1.prismpower", "second – é"));
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1, "nothing is left beside it");
        assert!(write(&folder.join("missing/x.csv"), b"").is_err());
        std::fs::write(&path, [0xff, 0xfe]).unwrap();
        assert!(read(&path).is_err(), "not text");
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
