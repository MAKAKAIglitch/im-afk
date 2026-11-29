use crate::{
    model::{InputEvent, MouseButton, RecordedAction},
    state::AppState,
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
            MOUSEEVENTF_HWHEEL, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP,
            MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_RIGHTDOWN,
            MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_WHEEL, MOUSEEVENTF_XDOWN,
            MOUSEEVENTF_XUP, XBUTTON1, XBUTTON2,
        },
        WindowsAndMessaging::SetCursorPos,
    },
};

#[derive(Clone, Copy)]
pub struct PlaybackConfig {
    pub repeat_forever: bool,
    pub repeat_count: u32,
    pub speed_percent: u32,
}

#[derive(Default)]
struct HeldInputs {
    keys: HashSet<(u32, u32, bool)>,
    buttons: HashSet<MouseButton>,
}

pub fn run(
    state: Arc<AppState>,
    actions: Vec<RecordedAction>,
    config: PlaybackConfig,
    stop: Arc<AtomicBool>,
) {
    let speed = (config.speed_percent.clamp(50, 200) as f64) / 100.0;
    let mut held = HeldInputs::default();
    let mut completed_loops = 0u32;

    while !stop.load(Ordering::SeqCst) {
        let started = Instant::now();

        for action in &actions {
            let target = Duration::from_secs_f64((action.at_us as f64 / 1_000_000.0) / speed);
            while started.elapsed() < target {
                if stop.load(Ordering::SeqCst) {
                    break;
                }
                let remaining = target.saturating_sub(started.elapsed());
                thread::sleep(remaining.min(Duration::from_millis(2)));
            }

            if stop.load(Ordering::SeqCst) {
                break;
            }
            apply_event(&action.event, &mut held);
        }

        if stop.load(Ordering::SeqCst) {
            break;
        }

        completed_loops = completed_loops.saturating_add(1);
        if !config.repeat_forever && completed_loops >= config.repeat_count.max(1) {
            break;
        }
    }

    release_all(&mut held);
    state.playback_finished();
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
        InputEvent::MouseMove { x, y } => unsafe {
            let _ = SetCursorPos(*x, *y);
        },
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
            send_mouse(flags, *delta as u32);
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
