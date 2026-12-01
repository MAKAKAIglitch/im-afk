use crate::{
    model::{InputEvent, MouseButton},
    state::APP_STATE,
};
use std::{ptr, thread};
use windows_sys::Win32::{
    Foundation::GetLastError,
    UI::Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey},
    System::LibraryLoader::GetModuleHandleW,
    UI::WindowsAndMessaging::{
        CallNextHookEx, GetMessageW, SetWindowsHookExW,
        UnhookWindowsHookEx, HC_ACTION, KBDLLHOOKSTRUCT,
        LLKHF_EXTENDED, LLKHF_INJECTED, LLMHF_INJECTED, MSLLHOOKSTRUCT, MSG,
        WH_KEYBOARD_LL, WH_MOUSE_LL, WM_HOTKEY, WM_KEYDOWN, WM_KEYUP,
        WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN, WM_MBUTTONUP,
        WM_MOUSEHWHEEL, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_RBUTTONDOWN,
        WM_RBUTTONUP, WM_SYSKEYDOWN, WM_SYSKEYUP, WM_XBUTTONDOWN,
        WM_XBUTTONUP,
    },
};

const HOTKEY_RECORD: i32 = 1;
const HOTKEY_PLAY: i32 = 2;
const HOTKEY_STOP: i32 = 3;
const MOD_NOREPEAT: u32 = 0x4000;
const VK_F7: u32 = 0x76;
const VK_F8: u32 = 0x77;
const VK_F9: u32 = 0x78;

pub fn start_listener() -> Result<(), String> {
    thread::Builder::new()
        .name("im-afk-win32-input".to_string())
        .spawn(run_message_loop)
        .map(|_| ())
        .map_err(|error| format!("Could not start the Windows input thread: {error}"))
}

fn run_message_loop() {
    let Some(state) = APP_STATE.get().cloned() else {
        return;
    };

    let module = unsafe { GetModuleHandleW(ptr::null()) };
    let keyboard_hook = unsafe {
        SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), module, 0)
    };
    let mouse_hook = unsafe {
        SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), module, 0)
    };

    if keyboard_hook.is_null() || mouse_hook.is_null() {
        let error = unsafe { GetLastError() };
        if !keyboard_hook.is_null() {
            unsafe { UnhookWindowsHookEx(keyboard_hook) };
        }
        if !mouse_hook.is_null() {
            unsafe { UnhookWindowsHookEx(mouse_hook) };
        }
        state.set_status(format!("Windows input hook could not be installed (error {error})."));
        return;
    }

    let mut unavailable = Vec::new();
    if unsafe { RegisterHotKey(ptr::null_mut(), HOTKEY_RECORD, MOD_NOREPEAT, VK_F7) } == 0 {
        unavailable.push("F7");
    }
    if unsafe { RegisterHotKey(ptr::null_mut(), HOTKEY_PLAY, MOD_NOREPEAT, VK_F8) } == 0 {
        unavailable.push("F8");
    }
    if unsafe { RegisterHotKey(ptr::null_mut(), HOTKEY_STOP, MOD_NOREPEAT, VK_F9) } == 0 {
        unavailable.push("F9");
    }

    if unavailable.is_empty() {
        state.set_status("Ready · F7 record · F8 play · F9 emergency stop");
    } else {
        state.set_status(format!(
            "Some global hotkeys are unavailable ({}). Use the app buttons.",
            unavailable.join(", ")
        ));
    }

    let mut message: MSG = unsafe { std::mem::zeroed() };
    loop {
        let result = unsafe { GetMessageW(&mut message, ptr::null_mut(), 0, 0) };
        if result <= 0 {
            break;
        }
        if message.message == WM_HOTKEY {
            match message.wParam as i32 {
                HOTKEY_RECORD => {
                    let anti_afk_running = crate::anti_afk::ANTI_AFK_STATE
                        .get()
                        .map(|controller| controller.is_running())
                        .unwrap_or(false);
                    if anti_afk_running {
                        state.set_status("Stop Anti-AFK before starting macro recording.");
                    } else {
                        let _ = state.toggle_recording();
                    }
                }
                HOTKEY_PLAY => {
                    let anti_afk_running = crate::anti_afk::ANTI_AFK_STATE
                        .get()
                        .map(|controller| controller.is_running())
                        .unwrap_or(false);
                    if anti_afk_running {
                        state.set_status("Stop Anti-AFK before starting macro playback.");
                    } else {
                        let _ = state.toggle_playback();
                    }
                }
                HOTKEY_STOP => {
                    if let Some(anti_afk) = crate::anti_afk::ANTI_AFK_STATE.get() {
                        anti_afk.stop();
                    }
                    let _ = state.emergency_stop();
                }
                _ => {}
            }
        }
    }

    unsafe {
        UnregisterHotKey(ptr::null_mut(), HOTKEY_RECORD);
        UnregisterHotKey(ptr::null_mut(), HOTKEY_PLAY);
        UnregisterHotKey(ptr::null_mut(), HOTKEY_STOP);
        UnhookWindowsHookEx(keyboard_hook);
        UnhookWindowsHookEx(mouse_hook);
    }
}

unsafe extern "system" fn keyboard_proc(code: i32, wparam: usize, lparam: isize) -> isize {
    if code == HC_ACTION as i32 {
        if let Some(state) = APP_STATE.get() {
            let data = unsafe { &*(lparam as *const KBDLLHOOKSTRUCT) };
            if data.flags & LLKHF_INJECTED == 0 {
                // Even reserved hotkeys count as deliberate user input during playback.
                state.on_user_input();

                if data.vkCode != VK_F7 && data.vkCode != VK_F8 && data.vkCode != VK_F9 {
                    let event = match wparam as u32 {
                        WM_KEYDOWN | WM_SYSKEYDOWN => Some(InputEvent::KeyDown {
                            vk_code: data.vkCode,
                            scan_code: data.scanCode,
                            extended: data.flags & LLKHF_EXTENDED != 0,
                        }),
                        WM_KEYUP | WM_SYSKEYUP => Some(InputEvent::KeyUp {
                            vk_code: data.vkCode,
                            scan_code: data.scanCode,
                            extended: data.flags & LLKHF_EXTENDED != 0,
                        }),
                        _ => None,
                    };
                    if let Some(event) = event {
                        state.record_action(event);
                    }
                }
            }
        }
    }

    unsafe { CallNextHookEx(ptr::null_mut(), code, wparam, lparam) }
}

unsafe extern "system" fn mouse_proc(code: i32, wparam: usize, lparam: isize) -> isize {
    if code == HC_ACTION as i32 {
        if let Some(state) = APP_STATE.get() {
            let data = unsafe { &*(lparam as *const MSLLHOOKSTRUCT) };
            if data.flags & LLMHF_INJECTED == 0 {
                let event = match wparam as u32 {
                    WM_MOUSEMOVE => Some(InputEvent::MouseMove {
                        x: data.pt.x,
                        y: data.pt.y,
                    }),
                    WM_LBUTTONDOWN => Some(InputEvent::MouseButtonDown { button: MouseButton::Left }),
                    WM_LBUTTONUP => Some(InputEvent::MouseButtonUp { button: MouseButton::Left }),
                    WM_RBUTTONDOWN => Some(InputEvent::MouseButtonDown { button: MouseButton::Right }),
                    WM_RBUTTONUP => Some(InputEvent::MouseButtonUp { button: MouseButton::Right }),
                    WM_MBUTTONDOWN => Some(InputEvent::MouseButtonDown { button: MouseButton::Middle }),
                    WM_MBUTTONUP => Some(InputEvent::MouseButtonUp { button: MouseButton::Middle }),
                    WM_XBUTTONDOWN => Some(InputEvent::MouseButtonDown { button: x_button(data.mouseData) }),
                    WM_XBUTTONUP => Some(InputEvent::MouseButtonUp { button: x_button(data.mouseData) }),
                    WM_MOUSEWHEEL => Some(InputEvent::MouseWheel {
                        delta: ((data.mouseData >> 16) as u16 as i16) as i32,
                        horizontal: false,
                    }),
                    WM_MOUSEHWHEEL => Some(InputEvent::MouseWheel {
                        delta: ((data.mouseData >> 16) as u16 as i16) as i32,
                        horizontal: true,
                    }),
                    _ => None,
                };
                if let Some(event) = event {
                    state.on_user_input();
                    state.record_action(event);
                }
            }
        }
    }

    unsafe { CallNextHookEx(ptr::null_mut(), code, wparam, lparam) }
}

fn x_button(mouse_data: u32) -> MouseButton {
    if (mouse_data >> 16) as u16 == 1 {
        MouseButton::X1
    } else {
        MouseButton::X2
    }
}
