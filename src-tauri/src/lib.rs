#![cfg_attr(not(windows), allow(dead_code))]

#[cfg(not(windows))]
compile_error!("im-afk currently supports Windows only.");

mod anti_afk;
mod input;
mod model;
mod playback;
mod state;
mod window;

use anti_afk::{AntiAfkConfig, AntiAfkController, AntiAfkSnapshot};
use model::Snapshot;
use state::AppState;
use std::{
    path::PathBuf,
    sync::{atomic::{AtomicBool, Ordering}, Arc},
    thread,
    time::{Duration, Instant},
};
use tauri::{Manager, State};

static CLOSE_REQUEST_PENDING: AtomicBool = AtomicBool::new(false);

#[tauri::command]
fn get_snapshot(state: State<'_, Arc<AppState>>) -> Snapshot {
    state.snapshot()
}

#[tauri::command]
fn toggle_recording(
    state: State<'_, Arc<AppState>>,
    anti_afk: State<'_, Arc<AntiAfkController>>,
) -> Result<Snapshot, String> {
    if anti_afk.is_running() {
        return Err("Stop Anti-AFK before starting macro recording.".into());
    }
    state.toggle_recording()
}

#[tauri::command(rename_all = "camelCase")]
fn start_playback(
    state: State<'_, Arc<AppState>>,
    anti_afk: State<'_, Arc<AntiAfkController>>,
    repeat_forever: bool,
    repeat_count: u32,
    speed_percent: u32,
) -> Result<Snapshot, String> {
    if anti_afk.is_running() {
        return Err("Stop Anti-AFK before starting macro playback.".into());
    }
    state.start_playback(repeat_forever, repeat_count, speed_percent)
}

#[tauri::command]
fn stop_playback(state: State<'_, Arc<AppState>>) -> Snapshot {
    state.stop_playback();
    state.snapshot()
}

#[tauri::command]
fn emergency_stop(
    state: State<'_, Arc<AppState>>,
    anti_afk: State<'_, Arc<AntiAfkController>>,
) -> Result<Snapshot, String> {
    anti_afk.stop();
    state.emergency_stop()
}

#[tauri::command]
fn get_anti_afk_state(state: State<'_, Arc<AntiAfkController>>) -> AntiAfkSnapshot {
    state.snapshot()
}

#[tauri::command]
fn update_anti_afk_config(
    state: State<'_, Arc<AntiAfkController>>,
    config: AntiAfkConfig,
) -> Result<AntiAfkSnapshot, String> {
    state.update_config(config)?;
    Ok(state.snapshot())
}

#[tauri::command]
fn start_anti_afk(
    state: State<'_, Arc<AntiAfkController>>,
    app_state: State<'_, Arc<AppState>>,
) -> Result<AntiAfkSnapshot, String> {
    let macro_state = app_state.snapshot();
    if macro_state.is_recording || macro_state.is_playing {
        return Err("Stop macro recording or playback before starting Anti-AFK.".into());
    }
    state.start()?;
    Ok(state.snapshot())
}

#[tauri::command]
fn stop_anti_afk(state: State<'_, Arc<AntiAfkController>>) -> AntiAfkSnapshot {
    state.stop();
    state.snapshot()
}

#[tauri::command]
fn list_anti_afk_profiles(state: State<'_, Arc<AntiAfkController>>) -> Result<Vec<String>, String> {
    state.list_profiles()
}

#[tauri::command]
fn save_anti_afk_profile(
    state: State<'_, Arc<AntiAfkController>>,
    name: String,
) -> Result<Vec<String>, String> {
    state.save_profile(&name)
}

#[tauri::command]
fn load_anti_afk_profile(
    state: State<'_, Arc<AntiAfkController>>,
    name: String,
) -> Result<AntiAfkSnapshot, String> {
    state.load_profile(&name)?;
    Ok(state.snapshot())
}

#[tauri::command]
fn delete_anti_afk_profile(
    state: State<'_, Arc<AntiAfkController>>,
    name: String,
) -> Result<Vec<String>, String> {
    state.delete_profile(&name)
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

#[tauri::command]
fn minimize_main_window(window: tauri::Window) -> Result<(), String> {
    window.minimize().map_err(|error| error.to_string())
}

#[tauri::command]
fn toggle_maximize_main_window(window: tauri::Window) -> Result<(), String> {
    let maximized = window.is_maximized().map_err(|error| error.to_string())?;
    if maximized {
        window.unmaximize().map_err(|error| error.to_string())
    } else {
        window.maximize().map_err(|error| error.to_string())
    }
}

#[tauri::command]
fn start_main_window_dragging(window: tauri::Window) -> Result<(), String> {
    window.start_dragging().map_err(|error| error.to_string())
}

#[tauri::command]
fn close_main_window(
    state: State<'_, Arc<AppState>>,
    anti_afk: State<'_, Arc<AntiAfkController>>,
    window: tauri::Window,
) -> Result<(), String> {
    anti_afk.stop();
    state.emergency_stop()?;

    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(900);
    while (state.snapshot().is_playing || anti_afk.is_running()) && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    if state.snapshot().is_playing || anti_afk.is_running() {
        return Err("Automation is still releasing its held inputs. Try closing again.".to_string());
    }

    window.destroy().map_err(|error| error.to_string())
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
            let anti_afk = Arc::new(AntiAfkController::new(data_dir.clone())?);
            let _ = anti_afk::ANTI_AFK_STATE.set(Arc::clone(&anti_afk));
            app.manage(anti_afk);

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
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                if CLOSE_REQUEST_PENDING.swap(true, Ordering::SeqCst) {
                    return;
                }

                if let Some(state) = state::APP_STATE.get().cloned() {
                    let closing_window = window.clone();
                    let _ = state.emergency_stop();
                    if let Some(anti_afk) = anti_afk::ANTI_AFK_STATE.get() {
                        anti_afk.stop();
                    }
                    thread::spawn(move || {
                        let deadline = Instant::now() + Duration::from_millis(900);
                        while (state.snapshot().is_playing || anti_afk::ANTI_AFK_STATE.get().map(|controller| controller.is_running()).unwrap_or(false)) && Instant::now() < deadline {
                            thread::sleep(Duration::from_millis(5));
                        }
                        if state.snapshot().is_playing || anti_afk::ANTI_AFK_STATE.get().map(|controller| controller.is_running()).unwrap_or(false) {
                            state.set_status("Close is waiting for automation to release held inputs. Try closing again.");
                            CLOSE_REQUEST_PENDING.store(false, Ordering::SeqCst);
                        } else {
                            let _ = closing_window.destroy();
                        }
                    });
                } else {
                    CLOSE_REQUEST_PENDING.store(false, Ordering::SeqCst);
                    let _ = window.destroy();
                }
            }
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
            minimize_main_window,
            toggle_maximize_main_window,
            start_main_window_dragging,
            close_main_window,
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
            list_profiles,
            get_anti_afk_state,
            update_anti_afk_config,
            start_anti_afk,
            stop_anti_afk,
            list_anti_afk_profiles,
            save_anti_afk_profile,
            load_anti_afk_profile,
            delete_anti_afk_profile
        ])
        .run(tauri::generate_context!())
        .expect("error while running im-afk");
}
