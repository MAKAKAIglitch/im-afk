use crate::model::{
    preview_action, InputEvent, MacroDocument, ProfileDocument, RecordedAction, Settings, Snapshot,
};
use crate::playback::{self, PlaybackConfig};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex, OnceLock,
    },
    thread,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter};

const MAX_ACTIONS: usize = 200_000;

const PLAYBACK_INPUT_GRACE_PERIOD: Duration = Duration::from_millis(500);

fn should_interrupt_playback(
    playing: bool,
    enabled: bool,
    already_interrupted: bool,
    within_startup_grace: bool,
) -> bool {
    playing && enabled && !already_interrupted && !within_startup_grace
}

pub static APP_STATE: OnceLock<Arc<AppState>> = OnceLock::new();

struct Core {
    document: MacroDocument,
    active_profile: Option<String>,
    recording: bool,
    playing: bool,
    recording_started: Option<Instant>,
    last_mouse_move: Option<(Instant, i32, i32)>,
    settings: Settings,
    status_message: String,
    playback_interrupted_by_user: bool,
    playback_input_grace_until: Option<Instant>,
}

pub struct AppState {
    app: AppHandle,
    macro_dir: PathBuf,
    profile_dir: PathBuf,
    core: Mutex<Core>,
    playback_stop: Arc<AtomicBool>,
    settings_path: PathBuf,
}

impl AppState {
    pub fn new(app: AppHandle, data_dir: PathBuf) -> std::io::Result<Self> {
        let macro_dir = data_dir.join("macros");
        let profile_dir = data_dir.join("profiles");
        fs::create_dir_all(&macro_dir)?;
        fs::create_dir_all(&profile_dir)?;

        let last_session = macro_dir.join("last-session.json");
        let document = read_document(&last_session).unwrap_or_default();
        let settings_path = data_dir.join("settings.json");
        let settings = read_settings(&settings_path).unwrap_or_default();

        Ok(Self {
            app,
            macro_dir,
            profile_dir,
            core: Mutex::new(Core {
                document,
                active_profile: None,
                recording: false,
                playing: false,
                recording_started: None,
                last_mouse_move: None,
                settings,
                status_message: "Press F7 to record · F8 to play · F9 to stop".to_string(),
                playback_interrupted_by_user: false,
                playback_input_grace_until: None,
            }),
            playback_stop: Arc::new(AtomicBool::new(false)),
            settings_path,
        })
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Core> {
        self.core.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn snapshot(&self) -> Snapshot {
        let core = self.lock();
        let duration_us = core.recording_started
            .map(|started| started.elapsed().as_micros() as u64)
            .unwrap_or(core.document.duration_us);
        let recent_actions = core
            .document
            .actions
            .iter()
            .rev()
            .take(6)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .map(preview_action)
            .collect();

        Snapshot {
            is_recording: core.recording,
            is_playing: core.playing,
            action_count: core.document.actions.len(),
            duration_ms: duration_us / 1_000,
            recent_actions,
            settings: core.settings.clone(),
            status_message: core.status_message.clone(),
            active_profile: core.active_profile.clone(),
        }
    }

    pub fn emit_update(&self) {
        let _ = self.app.emit("im-afk://state", self.snapshot());
    }

    pub fn notify(&self, message: impl Into<String>) {
        let message = message.into();
        self.lock().status_message = message.clone();
        let _ = self.app.emit("im-afk://notice", message);
        self.emit_update();
    }

    pub fn set_status(&self, message: impl Into<String>) {
        self.lock().status_message = message.into();
        self.emit_update();
    }

    pub fn start_recording(&self) -> Result<Snapshot, String> {
        {
            let mut core = self.lock();
            if core.playing {
                return Err("Stop playback before starting a recording.".to_string());
            }
            core.document = MacroDocument::default();
            core.recording = true;
            core.recording_started = Some(Instant::now());
            core.last_mouse_move = None;
            core.status_message = "Recording is active. Press F7 to finish.".to_string();
        }
        self.emit_update();
        Ok(self.snapshot())
    }

    pub fn stop_recording(&self) -> Result<Snapshot, String> {
        let document = {
            let mut core = self.lock();
            if !core.recording {
                drop(core);
                return Ok(self.snapshot());
            }
            core.document.duration_us = core.recording_started
                .map(|started| started.elapsed().as_micros() as u64)
                .unwrap_or(core.document.duration_us);
            core.recording = false;
            core.recording_started = None;
            core.last_mouse_move = None;
            core.document.name = "last-session".to_string();
            core.status_message = "Recording saved locally.".to_string();
            core.document.clone()
        };

        self.write_document("last-session", &document)?;
        self.emit_update();
        Ok(self.snapshot())
    }

    pub fn toggle_recording(&self) -> Result<Snapshot, String> {
        if self.lock().recording {
            self.stop_recording()
        } else {
            self.start_recording()
        }
    }

    pub fn record_action(&self, event: InputEvent) {
        let mut save_limited_session = None;
        {
            let mut core = self.lock();
            if !core.recording {
                return;
            }

            if core.document.actions.len() >= MAX_ACTIONS {
                core.document.duration_us = core.recording_started
                    .map(|started| started.elapsed().as_micros() as u64)
                    .unwrap_or(core.document.duration_us);
                core.recording = false;
                core.recording_started = None;
                core.last_mouse_move = None;
                core.status_message = "Recording stopped: the 200,000-action safety limit was reached.".to_string();
                core.document.name = "last-session".to_string();
                save_limited_session = Some(core.document.clone());
            } else {
                let now = Instant::now();
                if let InputEvent::MouseMove { x, y } = &event {
                    if !core.settings.capture_mouse_moves {
                        return;
                    }
                    if let Some((last_at, last_x, last_y)) = core.last_mouse_move {
                        if now.duration_since(last_at) < Duration::from_millis(8)
                            && last_x.abs_diff(*x) < 3
                            && last_y.abs_diff(*y) < 3
                        {
                            return;
                        }
                    }
                    core.last_mouse_move = Some((now, *x, *y));
                }

                let at_us = core.recording_started
                    .map(|started| started.elapsed().as_micros() as u64)
                    .unwrap_or(0);
                core.document.actions.push(RecordedAction { at_us, event });
            }
        }

        if let Some(document) = save_limited_session {
            let _ = self.write_document("last-session", &document);
            self.emit_update();
        }
    }

    pub fn set_capture_mouse_moves(&self, enabled: bool) -> Result<Snapshot, String> {
        let settings = {
            let mut core = self.lock();
            core.settings.capture_mouse_moves = enabled;
            core.settings.clone()
        };
        self.write_settings(&settings)?;
        self.emit_update();
        Ok(self.snapshot())
    }

    pub fn set_window_focus_mode(&self, mode: &str) -> Result<Snapshot, String> {
        if !matches!(mode, "disabled" | "stop" | "keep") {
            return Err("Unknown window focus mode.".to_string());
        }
        let settings = {
            let mut core = self.lock();
            if core.playing {
                return Err("Stop playback before changing window focus settings.".to_string());
            }
            core.settings.window_focus_mode = mode.to_string();
            core.settings.clone()
        };
        self.write_settings(&settings)?;
        self.emit_update();
        Ok(self.snapshot())
    }

    pub fn set_target_window(
        &self,
        executable_path: Option<&str>,
        title: Option<&str>,
    ) -> Result<Snapshot, String> {
        let selected = executable_path.filter(|path| !path.trim().is_empty());
        let selected_title = title.unwrap_or_default();
        if let Some(path) = selected {
            let exists = crate::window::list_open_windows().iter().any(|window| {
                window.executable_path.eq_ignore_ascii_case(path)
                    && window.title == selected_title
            });
            if !exists {
                return Err("That window is no longer available. Refresh the window list.".to_string());
            }
        }

        let settings = {
            let mut core = self.lock();
            if core.playing {
                return Err("Stop playback before changing the target window.".to_string());
            }
            if let Some(path) = selected {
                core.settings.target_window_exe_path = Some(path.to_string());
                core.settings.target_window_title = Some(selected_title.to_string());
            } else {
                core.settings.target_window_exe_path = None;
                core.settings.target_window_title = None;
                core.settings.window_focus_mode = "disabled".to_string();
            }
            core.settings.clone()
        };
        self.write_settings(&settings)?;
        self.emit_update();
        Ok(self.snapshot())
    }

    pub fn set_stop_on_user_input(&self, enabled: bool) -> Result<Snapshot, String> {
        let settings = {
            let mut core = self.lock();
            core.settings.stop_on_user_input = enabled;
            core.settings.clone()
        };
        self.write_settings(&settings)?;
        self.emit_update();
        Ok(self.snapshot())
    }

    /// Called only for physical, non-injected input reported by the Windows hooks.
    pub fn on_user_input(&self) {
        let should_stop = {
            let mut core = self.lock();
            let within_startup_grace = core.playback_input_grace_until
                .map_or(false, |deadline| Instant::now() < deadline);
            if should_interrupt_playback(
                core.playing,
                core.settings.stop_on_user_input,
                core.playback_interrupted_by_user,
                within_startup_grace,
            ) {
                core.playback_interrupted_by_user = true;
                core.status_message = "Your input was detected. Stopping the macro and returning control…".to_string();
                true
            } else {
                false
            }
        };
        if should_stop {
            self.playback_stop.store(true, Ordering::SeqCst);
            self.emit_update();
        }
    }

    pub fn update_playback_settings(
        &self,
        repeat_forever: bool,
        repeat_count: u32,
        speed_percent: u32,
    ) -> Result<Snapshot, String> {
        let mut core = self.lock();
        core.settings.repeat_forever = repeat_forever;
        core.settings.repeat_count = repeat_count.clamp(1, 10_000);
        core.settings.speed_percent = speed_percent.clamp(50, 200);
        let settings = core.settings.clone();
        drop(core);
        self.write_settings(&settings)?;
        self.emit_update();
        Ok(self.snapshot())
    }

    pub fn start_playback(
        self: &Arc<Self>,
        repeat_forever: bool,
        repeat_count: u32,
        speed_percent: u32,
    ) -> Result<Snapshot, String> {
        let (actions, duration_us, config, settings) = {
            let mut core = self.lock();
            if core.recording {
                return Err("Stop recording before playback.".to_string());
            }
            if core.playing {
                return Err("Playback is already running.".to_string());
            }
            if core.document.actions.is_empty() {
                return Err("Record or load a macro before playback.".to_string());
            }

            core.settings.repeat_forever = repeat_forever;
            core.settings.repeat_count = repeat_count.clamp(1, 10_000);
            core.settings.speed_percent = speed_percent.clamp(50, 200);
            core.playing = true;
            core.playback_interrupted_by_user = false;
            core.playback_input_grace_until = Some(Instant::now() + PLAYBACK_INPUT_GRACE_PERIOD);
            core.status_message = "Playback is running. Press F8 or F9 to stop.".to_string();

            (
                core.document.actions.clone(),
                core.document.duration_us.max(
                    core.document.actions.last().map(|action| action.at_us).unwrap_or(0)
                ),
                PlaybackConfig {
                    repeat_forever: core.settings.repeat_forever,
                    repeat_count: core.settings.repeat_count,
                    speed_percent: core.settings.speed_percent,
                    window_focus_mode: core.settings.window_focus_mode.clone(),
                    target_window_exe_path: core.settings.target_window_exe_path.clone(),
                    target_window_title: core.settings.target_window_title.clone(),
                },
                core.settings.clone(),
            )
        };

        if config.window_focus_mode != "disabled" {
            if let Err(error) = crate::window::prepare_playback_target(
                &config.window_focus_mode,
                config.target_window_exe_path.as_deref(),
                config.target_window_title.as_deref(),
            ) {
                self.lock().playing = false;
                self.set_status(error.clone());
                return Err(error);
            }
        }

        if let Err(error) = self.write_settings(&settings) {
            self.lock().playing = false;
            self.set_status(format!("Could not save playback settings: {error}"));
            return Err(error);
        }

        self.playback_stop.store(false, Ordering::SeqCst);
        self.emit_update();

        let state = Arc::clone(self);
        let stop = Arc::clone(&self.playback_stop);
        if let Err(error) = thread::Builder::new()
            .name("im-afk-playback".to_string())
            .spawn(move || playback::run(state, actions, duration_us, config, stop))
        {
            self.lock().playing = false;
            self.set_status(format!("Could not start playback thread: {error}"));
            return Err(format!("Could not start playback: {error}"));
        }

        Ok(self.snapshot())
    }

    pub fn toggle_playback(self: &Arc<Self>) -> Result<Snapshot, String> {
        let (playing, settings) = {
            let core = self.lock();
            (core.playing, core.settings.clone())
        };
        if playing {
            self.stop_playback();
            Ok(self.snapshot())
        } else {
            self.start_playback(
                settings.repeat_forever,
                settings.repeat_count,
                settings.speed_percent,
            )
        }
    }

    pub fn stop_playback(&self) {
        if self.lock().playing {
            self.playback_stop.store(true, Ordering::SeqCst);
            self.set_status("Stopping playback and releasing held inputs…");
        }
    }

    pub fn emergency_stop(&self) -> Result<Snapshot, String> {
        self.stop_playback();
        if self.lock().recording {
            self.stop_recording()?;
        }
        self.set_status("Emergency stop requested. Held inputs are being released.");
        Ok(self.snapshot())
    }

    pub fn playback_finished(&self, focus_error: Option<String>) {
        {
            let mut core = self.lock();
            core.playing = false;
            core.playback_input_grace_until = None;
            core.status_message = if let Some(message) = focus_error {
                message
            } else if core.playback_interrupted_by_user {
                core.playback_interrupted_by_user = false;
                "Playback interrupted by your input. Control returned to you.".to_string()
            } else {
                "Playback stopped. All held inputs were released.".to_string()
            };
        }
        self.emit_update();
    }

    pub fn clear_macro(&self) -> Result<Snapshot, String> {
        let document = {
            let mut core = self.lock();
            if core.recording || core.playing {
                return Err("Stop recording and playback before clearing the macro.".to_string());
            }
            core.document = MacroDocument::default();
            core.status_message = "Current recording cleared.".to_string();
            core.document.clone()
        };
        self.write_document("last-session", &document)?;
        self.emit_update();
        Ok(self.snapshot())
    }

    pub fn save_macro(&self, name: &str) -> Result<Vec<String>, String> {
        let safe_name = safe_macro_name(name)?;
        let document = {
            let core = self.lock();
            if core.recording || core.playing {
                return Err("Stop recording and playback before saving.".to_string());
            }
            if core.document.actions.is_empty() {
                return Err("There are no actions to save.".to_string());
            }
            let mut document = core.document.clone();
            document.name = safe_name.clone();
            document
        };
        self.write_document(&safe_name, &document)?;
        self.notify(format!("Saved macro: {safe_name}"));
        self.list_macros()
    }

    pub fn load_macro(&self, name: &str) -> Result<Snapshot, String> {
        let safe_name = safe_macro_name(name)?;
        let path = self.macro_dir.join(format!("{safe_name}.json"));
        let document = read_document(&path)
            .ok_or_else(|| format!("Macro not found or invalid: {safe_name}"))?;
        if document.version != 1 || document.actions.len() > MAX_ACTIONS {
            return Err("This macro version is not supported or contains too many actions.".to_string());
        }
        {
            let mut core = self.lock();
            if core.recording || core.playing {
                return Err("Stop recording and playback before loading a macro.".to_string());
            }
            core.document = document;
            core.status_message = format!("Loaded macro: {safe_name}");
        }
        self.emit_update();
        Ok(self.snapshot())
    }

    pub fn delete_macro(&self, name: &str) -> Result<Vec<String>, String> {
        let safe_name = safe_macro_name(name)?;
        let path = self.macro_dir.join(format!("{safe_name}.json"));
        if !path.exists() {
            return Err("Macro file does not exist.".to_string());
        }
        fs::remove_file(path).map_err(|error| format!("Could not delete macro: {error}"))?;
        self.notify(format!("Deleted macro: {safe_name}"));
        self.list_macros()
    }

    pub fn list_macros(&self) -> Result<Vec<String>, String> {
        let entries = fs::read_dir(&self.macro_dir)
            .map_err(|error| format!("Could not read macro library: {error}"))?;
        let mut names = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|value| value.to_str()) == Some("json") {
                if let Some(stem) = path.file_stem().and_then(|value| value.to_str()) {
                    if stem != "last-session" {
                        names.push(stem.to_string());
                    }
                }
            }
        }
        names.sort();
        Ok(names)
    }


    pub fn save_profile(&self, name: &str) -> Result<Vec<String>, String> {
        let safe_name = safe_profile_name(name)?;
        let profile = {
            let core = self.lock();
            if core.recording || core.playing {
                return Err("Stop recording and playback before saving a profile.".to_string());
            }
            ProfileDocument {
                version: 1,
                name: safe_name.clone(),
                settings: core.settings.clone(),
                macro_document: core.document.clone(),
            }
        };
        self.write_profile(&safe_name, &profile)?;
        {
            let mut core = self.lock();
            core.active_profile = Some(safe_name.clone());
        }
        self.notify(format!("Saved profile: {safe_name}"));
        self.list_profiles()
    }

    pub fn load_profile(&self, name: &str) -> Result<Snapshot, String> {
        let safe_name = safe_profile_name(name)?;
        let path = self.profile_dir.join(format!("{safe_name}.json"));
        let profile = read_profile(&path)
            .ok_or_else(|| format!("Profile not found or invalid: {safe_name}"))?;
        if profile.version != 1 || profile.macro_document.actions.len() > MAX_ACTIONS {
            return Err("This profile version is not supported or contains too many actions.".to_string());
        }
        {
            let mut core = self.lock();
            if core.recording || core.playing {
                return Err("Stop recording and playback before loading a profile.".to_string());
            }
            self.write_settings(&profile.settings)?;
            core.settings = profile.settings;
            core.document = profile.macro_document;
            core.active_profile = Some(safe_name.clone());
            core.status_message = format!("Loaded profile: {safe_name}");
        }
        self.emit_update();
        Ok(self.snapshot())
    }

    pub fn delete_profile(&self, name: &str) -> Result<Vec<String>, String> {
        let safe_name = safe_profile_name(name)?;
        let path = self.profile_dir.join(format!("{safe_name}.json"));
        if !path.exists() {
            return Err("Profile file does not exist.".to_string());
        }
        fs::remove_file(path).map_err(|error| format!("Could not delete profile: {error}"))?;
        {
            let mut core = self.lock();
            if core.active_profile.as_deref() == Some(safe_name.as_str()) {
                core.active_profile = None;
            }
        }
        self.notify(format!("Deleted profile: {safe_name}"));
        self.list_profiles()
    }

    pub fn list_profiles(&self) -> Result<Vec<String>, String> {
        let entries = fs::read_dir(&self.profile_dir)
            .map_err(|error| format!("Could not read profile library: {error}"))?;
        let mut names = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|value| value.to_str()) == Some("json") {
                if let Some(stem) = path.file_stem().and_then(|value| value.to_str()) {
                    names.push(stem.to_string());
                }
            }
        }
        names.sort();
        Ok(names)
    }

    fn write_profile(&self, name: &str, profile: &ProfileDocument) -> Result<(), String> {
        let safe_name = safe_profile_name(name)?;
        let path = self.profile_dir.join(format!("{safe_name}.json"));
        let encoded = serde_json::to_vec_pretty(profile)
            .map_err(|error| format!("Could not encode profile: {error}"))?;
        fs::write(path, encoded).map_err(|error| format!("Could not save profile: {error}"))
    }

    fn write_settings(&self, settings: &Settings) -> Result<(), String> {
        let encoded = serde_json::to_vec_pretty(settings)
            .map_err(|error| format!("Could not encode settings: {error}"))?;
        fs::write(&self.settings_path, encoded)
            .map_err(|error| format!("Could not save settings: {error}"))
    }

    fn write_document(&self, name: &str, document: &MacroDocument) -> Result<(), String> {
        let safe_name = safe_macro_name(name)?;
        let path = self.macro_dir.join(format!("{safe_name}.json"));
        let encoded = serde_json::to_vec_pretty(document)
            .map_err(|error| format!("Could not encode macro: {error}"))?;
        fs::write(path, encoded).map_err(|error| format!("Could not save macro: {error}"))
    }
}

fn read_settings(path: &Path) -> Option<Settings> {
    let bytes = fs::read(path).ok()?;
    serde_json::from_slice(&bytes).ok()
}

fn read_document(path: &Path) -> Option<MacroDocument> {
    let bytes = fs::read(path).ok()?;
    serde_json::from_slice(&bytes).ok()
}

fn read_profile(path: &Path) -> Option<ProfileDocument> {
    let bytes = fs::read(path).ok()?;
    serde_json::from_slice(&bytes).ok()
}

fn safe_profile_name(name: &str) -> Result<String, String> {
    let safe: String = name
        .trim()
        .chars()
        .filter(|character| character.is_ascii_alphanumeric() || *character == '-' || *character == '_')
        .take(48)
        .collect();
    if safe.is_empty() {
        return Err("Use a profile name containing letters, numbers, - or _.".to_string());
    }
    Ok(safe)
}

fn safe_macro_name(name: &str) -> Result<String, String> {
    let safe: String = name
        .trim()
        .chars()
        .filter(|character| character.is_ascii_alphanumeric() || *character == '-' || *character == '_')
        .take(48)
        .collect();
    if safe.is_empty() {
        return Err("Use a macro name containing letters, numbers, - or _.".to_string());
    }
    Ok(safe)
}


#[cfg(test)]
mod tests {
    use super::{safe_macro_name, safe_profile_name};

    #[test]
    fn macro_names_are_confined_to_safe_ascii_characters() {
        assert_eq!(safe_macro_name("  walk-cycle_01  ").unwrap(), "walk-cycle_01");
        assert_eq!(safe_macro_name("../private/macro.json").unwrap(), "privatemacrojson");
        assert!(safe_macro_name("...///").is_err());
    }

    #[test]
    fn profile_names_are_confined_to_safe_ascii_characters() {
        assert_eq!(safe_profile_name("  Minecraft-AFK_01  ").unwrap(), "Minecraft-AFK_01");
        assert!(safe_profile_name("...///").is_err());
    }

    #[test]
    fn macro_names_are_limited_to_48_characters() {
        let name = "a".repeat(80);
        assert_eq!(safe_macro_name(&name).unwrap().len(), 48);
    }
}


#[cfg(test)]
mod interruption_tests {
    use super::should_interrupt_playback;

    #[test]
    fn physical_input_interrupts_active_playback_when_enabled() {
        assert!(should_interrupt_playback(true, true, false, false));
    }

    #[test]
    fn physical_input_does_not_interrupt_when_disabled_or_idle() {
        assert!(!should_interrupt_playback(true, false, false, false));
        assert!(!should_interrupt_playback(false, true, false, false));
        assert!(!should_interrupt_playback(false, false, false, false));
    }

    #[test]
    fn repeated_input_does_not_retrigger_an_existing_interruption() {
        assert!(!should_interrupt_playback(true, true, true, false));
    }
 
    #[test]
    fn user_input_during_first_500ms_does_not_interrupt_playback() {
        assert!(!should_interrupt_playback(true, true, false, true));
    }

    #[test]
    fn user_input_after_startup_grace_interrupts_playback() {
        assert!(should_interrupt_playback(true, true, false, false));
    }
}
