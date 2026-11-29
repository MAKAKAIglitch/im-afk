use crate::{
    model::{InputEvent, MouseButton, RecordedAction},
    state::AppState,
    window,
};
use std::{
    collections::HashSet,
    mem::size_of,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    UI::{
        Input::KeyboardAndMouse::{
            SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT,
            KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE, MOUSEINPUT,
            MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_HWHEEL, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MOVE, MOUSEEVENTF_VIRTUALDESK,
            MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_RIGHTDOWN,
            MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_WHEEL, MOUSEEVENTF_XDOWN,
            MOUSEEVENTF_XUP,
        },
        WindowsAndMessaging::{GetSystemMetrics, XBUTTON1, XBUTTON2, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN},
    },
};

#[derive(Clone)]
pub struct PlaybackConfig {
    pub repeat_forever: bool,
    pub repeat_count: u32,
    pub speed_percent: u32,
    pub window_focus_mode: String,
    pub target_window_exe_path: Option<String>,
    pub target_window_title: Option<String>,
}

#[derive(Default)]
struct HeldInputs {
    keys: HashSet<(u32, u32, bool)>,
    buttons: HashSet<MouseButton>,
}

pub fn run(
    state: Arc<AppState>,
    actions: Vec<RecordedAction>,
    duration_us: u64,
    config: PlaybackConfig,
    stop: Arc<AtomicBool>,
) {
    let speed = (config.speed_percent.clamp(50, 200) as f64) / 100.0;
    let mut held = HeldInputs::default();
    let mut completed_loops = 0u32;
    let mut last_focus_check = Instant::now() - Duration::from_secs(1);
    let mut focus_error = None;
    let total_duration_us = duration_us.max(actions.last().map(|action| action.at_us).unwrap_or(0));

    while !stop.load(Ordering::SeqCst) {
        let started = Instant::now();

        for action in &actions {
            if !wait_until(
                started, action.at_us, speed, &stop, &config,
                &mut last_focus_check, &mut focus_error,
            ) {
                break;
            }
            if stop.load(Ordering::SeqCst) {
                break;
            }
            apply_event(&action.event, &mut held);
        }

        if stop.load(Ordering::SeqCst) {
            break;
        }

        if !wait_until(
            started, total_duration_us, speed, &stop, &config,
            &mut last_focus_check, &mut focus_error,
        ) {
            break;
        }

        release_all(&mut held);
        completed_loops = completed_loops.saturating_add(1);
        if !config.repeat_forever && completed_loops >= config.repeat_count.max(1) {
            break;
        }
    }

    release_all(&mut held);
    state.playback_finished(focus_error);
}

fn wait_until(
    started: Instant,
    target_us: u64,
    speed: f64,
    stop: &AtomicBool,
    config: &PlaybackConfig,
    last_focus_check: &mut Instant,
    focus_error: &mut Option<String>,
) -> bool {
    let target = Duration::from_secs_f64((target_us as f64 / 1_000_000.0) / speed);
    loop {
        if stop.load(Ordering::SeqCst) {
            return false;
        }

        if config.window_focus_mode != "disabled"
            && last_focus_check.elapsed() >= Duration::from_millis(30)
        {
            if let Err(error) = window::enforce_playback_focus(
                &config.window_focus_mode,
                config.target_window_exe_path.as_deref(),
                config.target_window_title.as_deref(),
            ) {
                *focus_error = Some(error);
                stop.store(true, Ordering::SeqCst);
                return false;
            }
            *last_focus_check = Instant::now();
        }

        if started.elapsed() >= target {
            return true;
        }

        let remaining = target.saturating_sub(started.elapsed());
        thread::sleep(remaining.min(Duration::from_millis(5)));
    }
}

fn apply_event(event: &InputEvent, held: &mut HeldInputs) {
    match event {
        InputEvent::KeyDown { vk_code, scan_code, extended } => {
            send_key(*vk_code, *scan_code, *extended, false);
            held.keys.insert((*vk_code, *scan_code, *extended));
        }
        InputEvent::KeyUp { vk_code, scan_code, extended } => {
            send_key(*vk_code, *scan_code, *extended, true);
            held.keys.remove(&(*vk_code, *scan_code, *extended));
        }
        InputEvent::MouseMove { x, y } => send_mouse_move(*x, *y),
        InputEvent::MouseButtonDown { button } => {
            send_mouse_button(button, false);
            held.buttons.insert(button.clone());
        }
        InputEvent::MouseButtonUp { button } => {
            send_mouse_button(button, true);
            held.buttons.remove(button);
        }
        InputEvent::MouseWheel { delta, horizontal } => {
            let flags = if *horizontal { MOUSEEVENTF_HWHEEL } else { MOUSEEVENTF_WHEEL };
            let data = ((*delta as i16 as u16 as u32) << 16);
            send_mouse(flags, data);
        }
    }
}

fn send_key(vk_code: u32, scan_code: u32, extended: bool, key_up: bool) {
    let mut flags = 0u32;
    let (vk, scan) = if scan_code != 0 {
        flags |= KEYEVENTF_SCANCODE;
        (0, scan_code as u16)
    } else {
        (vk_code as u16, 0)
    };
    if extended {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    if key_up {
        flags |= KEYEVENTF_KEYUP;
    }

    let input = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    unsafe {
        let _ = SendInput(1, &input, size_of::<INPUT>() as i32);
    }
}

fn send_mouse_move(x: i32, y: i32) {
    let (left, top, width, height) = unsafe {
        (
            GetSystemMetrics(SM_XVIRTUALSCREEN),
            GetSystemMetrics(SM_YVIRTUALSCREEN),
            GetSystemMetrics(SM_CXVIRTUALSCREEN).max(1),
            GetSystemMetrics(SM_CYVIRTUALSCREEN).max(1),
        )
    };
    let to_absolute = |value: i32, origin: i32, extent: i32| -> i32 {
        if extent <= 1 {
            0
        } else {
            (((value as i64 - origin as i64) * 65_535) / (extent as i64 - 1))
                .clamp(0, 65_535) as i32
        }
    };
    let input = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: to_absolute(x, left, width),
                dy: to_absolute(y, top, height),
                mouseData: 0,
                dwFlags: MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    unsafe {
        let _ = SendInput(1, &input, size_of::<INPUT>() as i32);
    }
}

fn send_mouse(flags: u32, data: u32) {
    let input = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: 0,
                dy: 0,
                mouseData: data,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    unsafe {
        let _ = SendInput(1, &input, size_of::<INPUT>() as i32);
    }
}

fn send_mouse_button(button: &MouseButton, key_up: bool) {
    let (flags, data) = match button {
        MouseButton::Left => (if key_up { MOUSEEVENTF_LEFTUP } else { MOUSEEVENTF_LEFTDOWN }, 0),
        MouseButton::Right => (if key_up { MOUSEEVENTF_RIGHTUP } else { MOUSEEVENTF_RIGHTDOWN }, 0),
        MouseButton::Middle => (if key_up { MOUSEEVENTF_MIDDLEUP } else { MOUSEEVENTF_MIDDLEDOWN }, 0),
        MouseButton::X1 => (if key_up { MOUSEEVENTF_XUP } else { MOUSEEVENTF_XDOWN }, XBUTTON1 as u32),
        MouseButton::X2 => (if key_up { MOUSEEVENTF_XUP } else { MOUSEEVENTF_XDOWN }, XBUTTON2 as u32),
    };
    send_mouse(flags, data);
}

fn release_all(held: &mut HeldInputs) {
    for (vk_code, scan_code, extended) in held.keys.drain() {
        send_key(vk_code, scan_code, extended, true);
    }
    for button in held.buttons.drain() {
        send_mouse_button(&button, true);
    }
}
