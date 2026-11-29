#![cfg_attr(not(windows), allow(dead_code))]

#[cfg(not(windows))]
compile_error!("im-afk currently supports Windows only.");

mod input;
mod model;
mod playback;
mod state;
mod window;

use model::Snapshot;
use state::AppState;
use std::{path::PathBuf, sync::Arc};
use tauri::{Manager, State};

#[tauri::command]
fn get_snapshot(state: State<'_, Arc<AppState>>) -> Snapshot {
    state.snapshot()
}

#[tauri::command]
fn toggle_recording(state: State<'_, Arc<AppState>>) -> Result<Snapshot, String> {
    state.toggle_recording()
}

#[tauri::command(rename_all = "camelCase")]
fn start_playback(
    state: State<'_, Arc<AppState>>,
    repeat_forever: bool,
    repeat_count: u32,
    speed_percent: u32,
) -> Result<Snapshot, String> {
    state.start_playback(repeat_forever, repeat_count, speed_percent)
}

#[tauri::command]
fn stop_playback(state: State<'_, Arc<AppState>>) -> Snapshot {
    state.stop_playback();
    state.snapshot()
}

#[tauri::command]
fn emergency_stop(state: State<'_, Arc<AppState>>) -> Result<Snapshot, String> {
    state.emergency_stop()
}

#[tauri::command]
fn clear_macro(state: State<'_, Arc<AppState>>) -> Result<Snapshot, String> {
    state.clear_macro()
}

#[tauri::command(rename_all = "camelCase")]
fn set_capture_mouse_moves(state: State<'_, Arc<AppState>>, enabled: bool) -> Result<Snapshot, String> {
    state.set_capture_mouse_moves(enabled)
}

#[tauri::command(rename_all = "camelCase")]
fn set_stop_on_user_input(state: State<'_, Arc<AppState>>, enabled: bool) -> Result<Snapshot, String> {
    state.set_stop_on_user_input(enabled)
}

#[tauri::command]
fn list_open_windows() -> Vec<window::WindowInfo> {
    window::list_open_windows()
}

#[tauri::command(rename_all = "camelCase")]
fn set_window_focus_mode(
    state: State<'_, Arc<AppState>>,
    mode: String,
) -> Result<Snapshot, String> {
    state.set_window_focus_mode(&mode)
}

#[tauri::command(rename_all = "camelCase")]
fn set_target_window(
    state: State<'_, Arc<AppState>>,
    executable_path: Option<String>,
    title: Option<String>,
) -> Result<Snapshot, String> {
    state.set_target_window(executable_path.as_deref(), title.as_deref())
}

#[tauri::command(rename_all = "camelCase")]
fn update_playback_settings(
    state: State<'_, Arc<AppState>>,
    repeat_forever: bool,
    repeat_count: u32,
    speed_percent: u32,
) -> Result<Snapshot, String> {
    state.update_playback_settings(repeat_forever, repeat_count, speed_percent)
}

#[tauri::command]
fn save_macro(state: State<'_, Arc<AppState>>, name: String) -> Result<Vec<String>, String> {
    state.save_macro(&name)
}

#[tauri::command]
fn load_macro(state: State<'_, Arc<AppState>>, name: String) -> Result<Snapshot, String> {
    state.load_macro(&name)
}

#[tauri::command]
fn delete_macro(state: State<'_, Arc<AppState>>, name: String) -> Result<Vec<String>, String> {
    state.delete_macro(&name)
}

#[tauri::command]
fn list_macros(state: State<'_, Arc<AppState>>) -> Result<Vec<String>, String> {
    state.list_macros()
}

#[tauri::command]
fn save_profile(state: State<'_, Arc<AppState>>, name: String) -> Result<Vec<String>, String> {
    state.save_profile(&name)
}

#[tauri::command]
fn load_profile(state: State<'_, Arc<AppState>>, name: String) -> Result<Snapshot, String> {
    state.load_profile(&name)
}

#[tauri::command]
fn delete_profile(state: State<'_, Arc<AppState>>, name: String) -> Result<Vec<String>, String> {
    state.delete_profile(&name)
}

#[tauri::command]
fn list_profiles(state: State<'_, Arc<AppState>>) -> Result<Vec<String>, String> {
    state.list_profiles()
}

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let data_dir: PathBuf = app.path().app_data_dir()?;
            let state = Arc::new(AppState::new(app.handle().clone(), data_dir)?);
            let _ = state::APP_STATE.set(Arc::clone(&state));
            app.manage(state);

            if let Err(error) = input::start_listener() {
                if let Some(state) = state::APP_STATE.get() {
                    state.set_status(error);
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_snapshot,
            toggle_recording,
            start_playback,
            stop_playback,
            emergency_stop,
            clear_macro,
            set_capture_mouse_moves,
            set_stop_on_user_input,
            list_open_windows,
            set_window_focus_mode,
            set_target_window,
            update_playback_settings,
            save_macro,
            load_macro,
            delete_macro,
            list_macros,
            save_profile,
            load_profile,
            delete_profile,
            list_profiles
        ])
        .run(tauri::generate_context!())
        .expect("error while running im-afk");
}
