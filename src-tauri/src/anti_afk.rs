use serde::{Deserialize, Serialize};
use std::{
    fs,
    mem::size_of,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYEVENTF_KEYUP,
    MOUSEINPUT, MOUSEEVENTF_MOVE,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AntiAfkConfig {
    pub keys: Vec<String>,
    pub random_order: bool,
    pub min_interval_ms: u32,
    pub max_interval_ms: u32,
    pub min_press_ms: u32,
    pub max_press_ms: u32,
    pub mouse_enabled: bool,
    pub mouse_interval_ms: u32,
    pub mouse_distance_px: u32,
    pub target_executable_path: Option<String>,
    pub target_title: Option<String>,
    pub background_mode: bool,
}

impl Default for AntiAfkConfig {
    fn default() -> Self {
        Self {
            keys: vec!["W".into(), "A".into(), "S".into(), "D".into()],
            random_order: true,
            min_interval_ms: 8_000,
            max_interval_ms: 18_000,
            min_press_ms: 120,
            max_press_ms: 450,
            mouse_enabled: false,
            mouse_interval_ms: 12_000,
            mouse_distance_px: 18,
            target_executable_path: None,
            target_title: None,
            background_mode: false,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct AntiAfkProfile {
    version: u32,
    name: String,
    config: AntiAfkConfig,
}

#[derive(Debug, Clone, Serialize)]
pub struct AntiAfkSnapshot {
    pub running: bool,
    pub config: AntiAfkConfig,
}

pub static ANTI_AFK_STATE: std::sync::OnceLock<Arc<AntiAfkController>> = std::sync::OnceLock::new();

pub struct AntiAfkController {
    config: Mutex<AntiAfkConfig>,
    config_path: PathBuf,
    profile_dir: PathBuf,
    stop: Arc<AtomicBool>,
    running: Arc<AtomicBool>,
}

impl AntiAfkController {
    pub fn new(data_dir: PathBuf) -> std::io::Result<Self> {
        let profile_dir = data_dir.join("anti-afk-profiles");
        fs::create_dir_all(&profile_dir)?;
        let config_path = data_dir.join("anti-afk-settings.json");
        let config = read_config(&config_path)
            .and_then(|value| validate_config(value).ok())
            .unwrap_or_default();
        Ok(Self {
            config: Mutex::new(config),
            config_path,
            profile_dir,
            stop: Arc::new(AtomicBool::new(false)),
            running: Arc::new(AtomicBool::new(false)),
        })
    }

    pub fn config(&self) -> AntiAfkConfig {
        self.config.lock().unwrap_or_else(|error| error.into_inner()).clone()
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    pub fn snapshot(&self) -> AntiAfkSnapshot {
        AntiAfkSnapshot {
            running: self.is_running(),
            config: self.config(),
        }
    }

    pub fn update_config(&self, config: AntiAfkConfig) -> Result<AntiAfkConfig, String> {
        if self.is_running() {
            return Err("Stop Anti-AFK before changing its settings.".into());
        }
        let config = validate_config(config)?;
        write_json(&self.config_path, &config)?;
        *self.config.lock().unwrap_or_else(|error| error.into_inner()) = config.clone();
        Ok(config)
    }

    pub fn start(&self) -> Result<(), String> {
        if self.running.swap(true, Ordering::SeqCst) {
            return Err("Anti-AFK is already running.".into());
        }
        let config = self.config();
        if config.keys.is_empty() && !config.mouse_enabled {
            self.running.store(false, Ordering::SeqCst);
            return Err("Enable at least one movement key or mouse movement.".into());
        }
        let target_hwnd = if config.background_mode {
            let Some(executable_path) = config.target_executable_path.as_deref().filter(|value| !value.trim().is_empty()) else {
                self.running.store(false, Ordering::SeqCst);
                return Err("Choose a target window before enabling background mode.".into());
            };
            match crate::window::resolve_background_target(executable_path, config.target_title.as_deref()) {
                Ok(hwnd) => Some(hwnd),
                Err(error) => {
                    self.running.store(false, Ordering::SeqCst);
                    return Err(error);
                }
            }
        } else {
            None
        };
        self.stop.store(false, Ordering::SeqCst);
        let stop = Arc::clone(&self.stop);
        let running = Arc::clone(&self.running);
        let spawn = thread::Builder::new()
            .name("im-afk-anti-afk".into())
            .spawn(move || run_loop(config, target_hwnd, stop, Arc::clone(&running)));
        if let Err(error) = spawn {
            self.running.store(false, Ordering::SeqCst);
            return Err(format!("Could not start Anti-AFK: {error}"));
        }
        Ok(())
    }

    pub fn stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
    }

    pub fn save_profile(&self, name: &str) -> Result<Vec<String>, String> {
        if self.is_running() {
            return Err("Stop Anti-AFK before saving a profile.".into());
        }
        let name = safe_name(name)?;
        let profile = AntiAfkProfile { version: 1, name: name.clone(), config: self.config() };
        write_json(&self.profile_dir.join(format!("{name}.json")), &profile)?;
        self.list_profiles()
    }

    pub fn load_profile(&self, name: &str) -> Result<AntiAfkConfig, String> {
        if self.is_running() {
            return Err("Stop Anti-AFK before loading a profile.".into());
        }
        let name = safe_name(name)?;
        let path = self.profile_dir.join(format!("{name}.json"));
        let bytes = fs::read(path).map_err(|error| format!("Could not read Anti-AFK profile: {error}"))?;
        let profile: AntiAfkProfile = serde_json::from_slice(&bytes)
            .map_err(|error| format!("Invalid Anti-AFK profile: {error}"))?;
        if profile.version != 1 {
            return Err("This Anti-AFK profile version is not supported.".into());
        }
        self.update_config(profile.config)
    }

    pub fn delete_profile(&self, name: &str) -> Result<Vec<String>, String> {
        if self.is_running() {
            return Err("Stop Anti-AFK before deleting a profile.".into());
        }
        let name = safe_name(name)?;
        let path = self.profile_dir.join(format!("{name}.json"));
        fs::remove_file(path).map_err(|error| format!("Could not delete Anti-AFK profile: {error}"))?;
        self.list_profiles()
    }

    pub fn list_profiles(&self) -> Result<Vec<String>, String> {
        let entries = fs::read_dir(&self.profile_dir)
            .map_err(|error| format!("Could not read Anti-AFK profiles: {error}"))?;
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
}

fn validate_config(mut config: AntiAfkConfig) -> Result<AntiAfkConfig, String> {
    let mut unique_keys = Vec::new();
    for key in config.keys {
        if matches!(key.as_str(), "W" | "A" | "S" | "D") && !unique_keys.contains(&key) {
            unique_keys.push(key);
        }
    }
    config.keys = unique_keys;
    if config.min_interval_ms == 0 || config.min_press_ms == 0 {
        return Err("Time intervals and key press duration must be greater than zero.".into());
    }
    config.min_interval_ms = config.min_interval_ms.clamp(250, 3_600_000);
    config.max_interval_ms = config.max_interval_ms.clamp(config.min_interval_ms, 3_600_000);
    config.min_press_ms = config.min_press_ms.clamp(30, 5_000);
    config.max_press_ms = config.max_press_ms.clamp(config.min_press_ms, 5_000);
    config.mouse_interval_ms = config.mouse_interval_ms.clamp(250, 3_600_000);
    config.mouse_distance_px = config.mouse_distance_px.clamp(1, 500);
    config.target_executable_path = config.target_executable_path
        .map(|path| path.trim().to_string())
        .filter(|path| !path.is_empty());
    config.target_title = config.target_title
        .map(|title| title.trim().to_string())
        .filter(|title| !title.is_empty());
    if config.background_mode && config.target_executable_path.is_none() {
        return Err("Choose a target window before enabling background mode.".into());
    }
    if config.keys.is_empty() && !config.mouse_enabled {
        return Err("Enable at least one movement key or mouse movement.".into());
    }
    Ok(config)
}

fn run_loop(config: AntiAfkConfig, target_hwnd: Option<isize>, stop: Arc<AtomicBool>, running: Arc<AtomicBool>) {
    let mut rng = seed_rng();
    let mut next_key_at = Instant::now() + Duration::from_millis(random_range(
        &mut rng, config.min_interval_ms, config.max_interval_ms,
    ) as u64);
    let mut next_mouse_at = Instant::now() + Duration::from_millis(config.mouse_interval_ms as u64);
    let mut key_index = 0usize;

    while !stop.load(Ordering::SeqCst) {
        let now = Instant::now();
        if !config.keys.is_empty() && now >= next_key_at {
            let index = if config.random_order {
                random_range(&mut rng, 0, config.keys.len() as u32 - 1) as usize
            } else {
                let current = key_index % config.keys.len();
                key_index = key_index.wrapping_add(1);
                current
            };
            let vk = key_code(&config.keys[index]);
            let duration = random_range(&mut rng, config.min_press_ms, config.max_press_ms);
            let key_down_ok = if let Some(hwnd) = target_hwnd {
                crate::window::post_background_key(hwnd, vk, false).is_ok()
            } else {
                send_key(vk, false);
                true
            };
            if !key_down_ok {
                stop.store(true, Ordering::SeqCst);
                break;
            }
            let until = Instant::now() + Duration::from_millis(duration as u64);
            while Instant::now() < until && !stop.load(Ordering::SeqCst) {
                thread::sleep(Duration::from_millis(5));
            }
            if let Some(hwnd) = target_hwnd {
                if crate::window::post_background_key(hwnd, vk, true).is_err() {
                    stop.store(true, Ordering::SeqCst);
                    break;
                }
            } else {
                send_key(vk, true);
            }
            next_key_at = Instant::now() + Duration::from_millis(random_range(
                &mut rng, config.min_interval_ms, config.max_interval_ms,
            ) as u64);
        }

        if config.mouse_enabled && Instant::now() >= next_mouse_at && !stop.load(Ordering::SeqCst) {
            let distance = config.mouse_distance_px as i32;
            let mut dx = random_range(&mut rng, 0, (distance * 2) as u32) as i32 - distance;
            let mut dy = random_range(&mut rng, 0, (distance * 2) as u32) as i32 - distance;
            let length = ((dx * dx + dy * dy) as f64).sqrt();
            if length > distance as f64 {
                let scale = distance as f64 / length;
                dx = (dx as f64 * scale).round() as i32;
                dy = (dy as f64 * scale).round() as i32;
            }
            let mouse_ok = if let Some(hwnd) = target_hwnd {
                crate::window::post_background_mouse_move(hwnd, dx, dy).is_ok()
            } else {
                send_mouse_move(dx, dy);
                true
            };
            if !mouse_ok {
                stop.store(true, Ordering::SeqCst);
                break;
            }
            next_mouse_at = Instant::now() + Duration::from_millis(config.mouse_interval_ms as u64);
        }

        thread::sleep(Duration::from_millis(10));
    }
    running.store(false, Ordering::SeqCst);
}

fn key_code(key: &str) -> u16 {
    match key { "W" => 0x57, "A" => 0x41, "S" => 0x53, "D" => 0x44, _ => 0 }
}

fn send_key(vk: u16, key_up: bool) {
    let input = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: if key_up { KEYEVENTF_KEYUP } else { 0 },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    unsafe { let _ = SendInput(1, &input, size_of::<INPUT>() as i32); }
}

fn send_mouse_move(dx: i32, dy: i32) {
    let input = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx,
                dy,
                mouseData: 0,
                dwFlags: MOUSEEVENTF_MOVE,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    unsafe { let _ = SendInput(1, &input, size_of::<INPUT>() as i32); }
}

fn seed_rng() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos() as u64
        ^ (std::process::id() as u64).rotate_left(17)
}

fn random_range(state: &mut u64, min: u32, max: u32) -> u32 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    min + (*state as u32 % (max.saturating_sub(min).saturating_add(1)))
}

fn safe_name(name: &str) -> Result<String, String> {
    let safe: String = name.trim().chars()
        .filter(|character| character.is_ascii_alphanumeric() || *character == '-' || *character == '_')
        .take(48).collect();
    if safe.is_empty() {
        return Err("Use a profile name containing letters, numbers, - or _.".into());
    }
    Ok(safe)
}

fn read_config(path: &Path) -> Option<AntiAfkConfig> {
    let bytes = fs::read(path).ok()?;
    serde_json::from_slice(&bytes).ok()
}

fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let encoded = serde_json::to_vec_pretty(value)
        .map_err(|error| format!("Could not encode Anti-AFK data: {error}"))?;
    fs::write(path, encoded).map_err(|error| format!("Could not save Anti-AFK data: {error}"))
}

#[cfg(test)]
mod tests {
    use super::{validate_config, AntiAfkConfig};

    #[test]
    fn default_anti_afk_config_uses_random_wasd_and_no_mouse_motion() {
        let config = AntiAfkConfig::default();
        assert_eq!(config.keys, vec!["W", "A", "S", "D"]);
        assert!(config.random_order);
        assert!(!config.mouse_enabled);
    }

    #[test]
    fn config_validation_clamps_ranges_and_removes_unsupported_keys() {
        let mut config = AntiAfkConfig::default();
        config.keys = vec!["W".into(), "ALT".into(), "A".into(), "W".into()];
        config.min_interval_ms = 100;
        config.max_interval_ms = 50;
        config.min_press_ms = 10;
        config.max_press_ms = 20;
        let validated = validate_config(config).unwrap();
        assert_eq!(validated.keys, vec!["W", "A"]);
        assert_eq!(validated.min_interval_ms, 250);
        assert!(validated.max_interval_ms >= validated.min_interval_ms);
        assert_eq!(validated.min_press_ms, 30);
        assert!(validated.max_press_ms >= validated.min_press_ms);
    }

    #[test]
    fn config_requires_at_least_one_enabled_input() {
        let mut config = AntiAfkConfig::default();
        config.keys.clear();
        config.mouse_enabled = false;
        assert!(validate_config(config).is_err());
    }

    #[test]
    fn background_mode_requires_a_selected_window() {
        let mut config = AntiAfkConfig::default();
        config.background_mode = true;
        assert!(validate_config(config).is_err());

        config.target_executable_path = Some("C:\\Games\\game.exe".into());
        config.target_title = Some("Game".into());
        let validated = validate_config(config).unwrap();
        assert!(validated.background_mode);
        assert_eq!(validated.target_title.as_deref(), Some("Game"));
    }
}
