use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    X1,
    X2,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum InputEvent {
    KeyDown {
        vk_code: u32,
        scan_code: u32,
        extended: bool,
    },
    KeyUp {
        vk_code: u32,
        scan_code: u32,
        extended: bool,
    },
    MouseMove {
        x: i32,
        y: i32,
    },
    MouseButtonDown {
        button: MouseButton,
    },
    MouseButtonUp {
        button: MouseButton,
    },
    MouseWheel {
        delta: i32,
        horizontal: bool,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordedAction {
    pub at_us: u64,
    #[serde(flatten)]
    pub event: InputEvent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MacroDocument {
    pub version: u32,
    pub name: String,
    #[serde(default)]
    pub duration_us: u64,
    pub actions: Vec<RecordedAction>,
}

impl Default for MacroDocument {
    fn default() -> Self {
        Self {
            version: 1,
            name: "last-session".to_string(),
            duration_us: 0,
            actions: Vec::new(),
        }
    }
}

/// A portable local preset containing playback settings and its own macro.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileDocument {
    pub version: u32,
    pub name: String,
    pub settings: Settings,
    pub macro_document: MacroDocument,
}

#[derive(Debug, Clone, Serialize)]
pub struct ActionPreview {
    pub time: String,
    pub label: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub capture_mouse_moves: bool,
    pub stop_on_user_input: bool,
    pub speed_percent: u32,
    pub repeat_forever: bool,
    pub repeat_count: u32,
    pub window_focus_mode: String,
    pub target_window_exe_path: Option<String>,
    pub target_window_title: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            capture_mouse_moves: true,
            stop_on_user_input: false,
            speed_percent: 100,
            repeat_forever: true,
            repeat_count: 1,
            window_focus_mode: "disabled".to_string(),
            target_window_exe_path: None,
            target_window_title: None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Snapshot {
    pub is_recording: bool,
    pub is_playing: bool,
    pub action_count: usize,
    pub duration_ms: u64,
    pub recent_actions: Vec<ActionPreview>,
    pub settings: Settings,
    pub status_message: String,
    pub active_profile: Option<String>,
}

pub fn preview_action(action: &RecordedAction) -> ActionPreview {
    let total_ms = action.at_us / 1_000;
    let minutes = total_ms / 60_000;
    let seconds = (total_ms % 60_000) / 1_000;
    let millis = total_ms % 1_000;
    let time = format!("{minutes:02}:{seconds:02}.{millis:03}");

    let (label, detail) = match &action.event {
        InputEvent::KeyDown { vk_code, .. } => (key_name(*vk_code), "Key down".to_string()),
        InputEvent::KeyUp { vk_code, .. } => (key_name(*vk_code), "Key up".to_string()),
        InputEvent::MouseMove { x, y } => ("Mouse".to_string(), format!("Move to {x}, {y}")),
        InputEvent::MouseButtonDown { button } => (button_name(button), "Button down".to_string()),
        InputEvent::MouseButtonUp { button } => (button_name(button), "Button up".to_string()),
        InputEvent::MouseWheel { delta, horizontal } => {
            let axis = if *horizontal { "Horizontal wheel" } else { "Wheel" };
            (axis.to_string(), format!("{delta:+}"))
        }
    };

    ActionPreview { time, label, detail }
}

fn button_name(button: &MouseButton) -> String {
    match button {
        MouseButton::Left => "Mouse Left".to_string(),
        MouseButton::Right => "Mouse Right".to_string(),
        MouseButton::Middle => "Mouse Middle".to_string(),
        MouseButton::X1 => "Mouse X1".to_string(),
        MouseButton::X2 => "Mouse X2".to_string(),
    }
}

fn key_name(vk: u32) -> String {
    match vk {
        0x08 => "BACKSPACE".to_string(),
        0x09 => "TAB".to_string(),
        0x0D => "ENTER".to_string(),
        0x10 => "SHIFT".to_string(),
        0x11 => "CTRL".to_string(),
        0x12 => "ALT".to_string(),
        0x13 => "PAUSE".to_string(),
        0x14 => "CAPS".to_string(),
        0x1B => "ESC".to_string(),
        0x20 => "SPACE".to_string(),
        0x21 => "PAGE UP".to_string(),
        0x22 => "PAGE DOWN".to_string(),
        0x23 => "END".to_string(),
        0x24 => "HOME".to_string(),
        0x25 => "←".to_string(),
        0x26 => "↑".to_string(),
        0x27 => "→".to_string(),
        0x28 => "↓".to_string(),
        0x2D => "INSERT".to_string(),
        0x2E => "DELETE".to_string(),
        0x5B => "L-WIN".to_string(),
        0x5C => "R-WIN".to_string(),
        0x60..=0x69 => format!("NUM {}", vk - 0x60),
        0x70..=0x87 => format!("F{}", vk - 0x70 + 1),
        0x30..=0x39 | 0x41..=0x5A => char::from_u32(vk).unwrap_or('?').to_string(),
        _ => format!("VK {vk:02X}"),
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn macro_document_round_trips_key_and_mouse_events() {
        let document = MacroDocument {
            version: 1,
            name: "test-sequence".to_string(),
            duration_us: 2_500_000,
            actions: vec![
                RecordedAction {
                    at_us: 120_000,
                    event: InputEvent::KeyDown {
                        vk_code: 0x57,
                        scan_code: 0x11,
                        extended: false,
                    },
                },
                RecordedAction {
                    at_us: 840_000,
                    event: InputEvent::MouseButtonUp {
                        button: MouseButton::Left,
                    },
                },
                RecordedAction {
                    at_us: 1_200_000,
                    event: InputEvent::MouseWheel {
                        delta: -120,
                        horizontal: true,
                    },
                },
            ],
        };

        let encoded = serde_json::to_string(&document).expect("document should serialize");
        let decoded: MacroDocument =
            serde_json::from_str(&encoded).expect("document should deserialize");

        assert_eq!(decoded.version, 1);
        assert_eq!(decoded.name, "test-sequence");
        assert_eq!(decoded.duration_us, 2_500_000);
        assert_eq!(decoded.actions.len(), 3);
        assert!(matches!(
            &decoded.actions[0].event,
            InputEvent::KeyDown { vk_code: 0x57, .. }
        ));
        assert!(matches!(
            &decoded.actions[1].event,
            InputEvent::MouseButtonUp {
                button: MouseButton::Left
            }
        ));
        assert!(matches!(
            &decoded.actions[2].event,
            InputEvent::MouseWheel {
                delta: -120,
                horizontal: true
            }
        ));
    }

    #[test]
    fn user_interruption_setting_defaults_to_disabled_and_round_trips() {
        let defaults = Settings::default();
        assert!(!defaults.stop_on_user_input);

        let mut changed = defaults;
        changed.stop_on_user_input = false;
        let encoded = serde_json::to_string(&changed).expect("settings should serialize");
        let decoded: Settings =
            serde_json::from_str(&encoded).expect("settings should deserialize");
        assert!(!decoded.stop_on_user_input);
    }

    #[test]
    fn window_focus_preferences_round_trip_and_old_settings_get_safe_defaults() {
        let mut settings = Settings::default();
        settings.window_focus_mode = "keep".to_string();
        settings.target_window_exe_path = Some("C:\\Games\\game.exe".to_string());
        settings.target_window_title = Some("Game".to_string());

        let encoded = serde_json::to_string(&settings).expect("settings should serialize");
        let decoded: Settings = serde_json::from_str(&encoded).expect("settings should deserialize");
        assert_eq!(decoded.window_focus_mode, "keep");
        assert_eq!(decoded.target_window_exe_path.as_deref(), Some("C:\\Games\\game.exe"));
        assert_eq!(decoded.target_window_title.as_deref(), Some("Game"));

        let old_settings = serde_json::json!({
            "capture_mouse_moves": true,
            "stop_on_user_input": true,
            "speed_percent": 100,
            "repeat_forever": true,
            "repeat_count": 1
        });
        let old: Settings = serde_json::from_value(old_settings).expect("old profiles remain compatible");
        assert_eq!(old.window_focus_mode, "disabled");
        assert!(old.target_window_exe_path.is_none());
    }

    #[test]
    fn old_settings_files_without_interruption_field_default_to_disabled() {
        let old_settings = serde_json::json!({
            "capture_mouse_moves": true,
            "speed_percent": 100,
            "repeat_forever": true,
            "repeat_count": 1
        });
        let decoded: Settings =
            serde_json::from_value(old_settings).expect("old settings should still load");
        assert!(!decoded.stop_on_user_input);
    }

    #[test]
    fn profile_document_round_trips_settings_and_macro() {
        let profile = ProfileDocument {
            version: 1,
            name: "minecraft-afk".to_string(),
            settings: Settings {
                capture_mouse_moves: false,
                stop_on_user_input: true,
                speed_percent: 125,
                repeat_forever: false,
                repeat_count: 7,
                window_focus_mode: "stop".to_string(),
                target_window_exe_path: Some("C:\\Games\\game.exe".to_string()),
                target_window_title: Some("Game".to_string()),
            },
            macro_document: MacroDocument {
                version: 1,
                name: "jump-loop".to_string(),
                duration_us: 900_000,
                actions: vec![RecordedAction {
                    at_us: 100_000,
                    event: InputEvent::KeyDown {
                        vk_code: 0x20,
                        scan_code: 0x39,
                        extended: false,
                    },
                }],
            },
        };

        let encoded = serde_json::to_string(&profile).expect("profile should serialize");
        let decoded: ProfileDocument =
            serde_json::from_str(&encoded).expect("profile should deserialize");

        assert_eq!(decoded.version, 1);
        assert_eq!(decoded.name, "minecraft-afk");
        assert!(!decoded.settings.capture_mouse_moves);
        assert_eq!(decoded.settings.speed_percent, 125);
        assert_eq!(decoded.settings.repeat_count, 7);
        assert_eq!(decoded.settings.window_focus_mode, "stop");
        assert_eq!(
            decoded.settings.target_window_exe_path.as_deref(),
            Some("C:\\Games\\game.exe")
        );
        assert_eq!(decoded.settings.target_window_title.as_deref(), Some("Game"));
        assert_eq!(decoded.macro_document.name, "jump-loop");
        assert_eq!(decoded.macro_document.actions.len(), 1);
    }

    #[test]
    fn action_preview_formats_elapsed_time_and_key_name() {
        let action = RecordedAction {
            at_us: 1_234_567,
            event: InputEvent::KeyDown {
                vk_code: 0x20,
                scan_code: 0x39,
                extended: false,
            },
        };

        let preview = preview_action(&action);
        assert_eq!(preview.time, "00:01.234");
        assert_eq!(preview.label, "SPACE");
        assert_eq!(preview.detail, "Key down");
    }
}
