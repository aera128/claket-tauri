//! Claket Tauri backend entry point.

mod audio;
mod error;

use audio::AudioState;
use error::AppError;
use tauri::{Emitter, Listener, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

/// Registers a global shortcut that emits `global-shortcut-triggered` on press.
#[tauri::command]
async fn register_global_shortcut(
    app: tauri::AppHandle,
    shortcut: String,
    button_id: u32,
) -> Result<(), String> {
    let shortcut_obj = shortcut
        .parse::<Shortcut>()
        .map_err(|e| AppError::InvalidShortcut(e.to_string()))?;

    app.global_shortcut()
        .on_shortcut(shortcut_obj, move |app, _shortcut, event| {
            if event.state == ShortcutState::Pressed {
                let _ = app.emit("global-shortcut-triggered", button_id);
            }
        })
        .map_err(|e| AppError::RegisterShortcut(e.to_string()))?;

    Ok(())
}

/// Unregisters a previously registered global shortcut.
#[tauri::command]
async fn unregister_global_shortcut(app: tauri::AppHandle, shortcut: String) -> Result<(), String> {
    let shortcut_obj = shortcut
        .parse::<Shortcut>()
        .map_err(|e| AppError::InvalidShortcut(e.to_string()))?;

    app.global_shortcut()
        .unregister(shortcut_obj)
        .map_err(|e| AppError::UnregisterShortcut(e.to_string()))?;

    Ok(())
}

/// Extracts the first dropped path and the drop coordinates from a
/// `tauri://drag-drop` event payload.
fn parse_drop_event(payload: &str) -> Option<(String, f64, f64)> {
    let payload: serde_json::Value = serde_json::from_str(payload).ok()?;
    let path = payload
        .get("paths")?
        .as_array()?
        .first()?
        .as_str()?
        .to_owned();
    let position = payload.get("position")?;
    let x = position.get("x")?.as_f64()?;
    let y = position
        .get("y")
        .and_then(serde_json::Value::as_f64)
        .unwrap_or(0.0);
    Some((path, x, y))
}

/// Builds and runs the Tauri application.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let handle = app.handle().clone();

            app.manage(AudioState::new(handle.clone()));

            app.listen_any("tauri://drag-drop", move |event| {
                if let Some((path, x, y)) = parse_drop_event(event.payload()) {
                    let _ = handle.emit(
                        "file-dropped",
                        serde_json::json!({
                            "path": path,
                            "x": x,
                            "y": y
                        }),
                    );
                }
            });
            Ok(())
        })
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            audio::list_audio_devices,
            audio::set_audio_device,
            audio::update_master_volume,
            audio::play_sound,
            audio::preload_sound,
            audio::toggle_pause_instance,
            audio::stop_instance,
            audio::seek_instance,
            audio::stop_all,
            audio::update_button_volume,
            audio::save_sound_file,
            audio::delete_sound_file,
            register_global_shortcut,
            unregister_global_shortcut
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
