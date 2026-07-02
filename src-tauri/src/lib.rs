use std::sync::Mutex;
use tauri::{Manager, RunEvent, Emitter};

struct OpenedFile(Mutex<Option<String>>);

#[tauri::command]
fn get_opened_file(state: tauri::State<OpenedFile>) -> Option<String> {
    state.0.lock().unwrap().clone()
}

#[tauri::command]
fn read_html_file(path: String) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let opened_file = OpenedFile(Mutex::new(None));

    tauri::Builder::default()
        .setup(|app| {
            #[cfg(target_os = "macos")]
            {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window_vibrancy::apply_vibrancy(
                        &window, 
                        window_vibrancy::NSVisualEffectMaterial::HudWindow, 
                        None, 
                        None
                    );
                }
            }
            Ok(())
        })
        .manage(opened_file)
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![get_opened_file, read_html_file])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app_handle, event| {
            if let RunEvent::Opened { urls } = event {
                if let Some(url) = urls.first() {
                    if let Ok(path) = url.to_file_path() {
                        let path_str = path.to_string_lossy().to_string();
                        let state: tauri::State<OpenedFile> = app_handle.state();
                        *state.0.lock().unwrap() = Some(path_str.clone());
                        let _ = app_handle.emit("open-file", path_str);
                    }
                }
            }
        });
}
