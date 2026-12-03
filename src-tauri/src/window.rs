use serde::Serialize;
use std::{path::Path, thread, time::Duration};
use windows_sys::Win32::{
    Foundation::{CloseHandle, HWND, RECT},
    System::Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION},
    UI::WindowsAndMessaging::{
        EnumWindows, GetClientRect, GetForegroundWindow, GetWindow, GetWindowTextLengthW,
        GetWindowTextW, GetWindowThreadProcessId, IsWindow, IsWindowVisible, PostMessageW,
        SetForegroundWindow, ShowWindow, GW_OWNER, SW_RESTORE, WM_KEYDOWN, WM_KEYUP,
        WM_MOUSEMOVE,
    },
};

#[derive(Debug, Clone, Serialize)]
pub struct WindowInfo {
    #[serde(skip_serializing)]
    pub window_id: u64,
    pub title: String,
    pub process_name: String,
    pub executable_path: String,
}

struct WindowCollector {
    windows: Vec<WindowInfo>,
}

pub fn list_open_windows() -> Vec<WindowInfo> {
    let mut collector = WindowCollector { windows: Vec::new() };
    unsafe {
        EnumWindows(Some(collect_window), &mut collector as *mut _ as isize);
    }
    collector.windows.sort_by(|left, right| {
        left.process_name
            .to_lowercase()
            .cmp(&right.process_name.to_lowercase())
            .then_with(|| left.title.to_lowercase().cmp(&right.title.to_lowercase()))
    });
    collector.windows
}

unsafe extern "system" fn collect_window(hwnd: HWND, parameter: isize) -> i32 {
    let collector = unsafe { &mut *(parameter as *mut WindowCollector) };
    if unsafe { IsWindowVisible(hwnd) } == 0 || !unsafe { GetWindow(hwnd, GW_OWNER) }.is_null() {
        return 1;
    }

    let Some(title) = read_window_title(hwnd) else {
        return 1;
    };

    let mut process_id = 0u32;
    unsafe { GetWindowThreadProcessId(hwnd, &mut process_id) };
    if process_id == 0 {
        return 1;
    }
    let Some(executable_path) = process_image_path(process_id) else {
        return 1;
    };
    let process_name = Path::new(&executable_path)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("Unknown process")
        .to_string();

    collector.windows.push(WindowInfo {
        window_id: hwnd as usize as u64,
        title,
        process_name,
        executable_path,
    });
    1
}

fn read_window_title(hwnd: HWND) -> Option<String> {
    let title_length = unsafe { GetWindowTextLengthW(hwnd) };
    if title_length <= 0 {
        return None;
    }
    let mut buffer = vec![0u16; (title_length as usize + 1).min(2048)];
    let copied = unsafe { GetWindowTextW(hwnd, buffer.as_mut_ptr(), buffer.len() as i32) };
    if copied <= 0 {
        return None;
    }
    let title = String::from_utf16_lossy(&buffer[..copied as usize]).trim().to_string();
    (!title.is_empty()).then_some(title)
}

fn process_image_path(process_id: u32) -> Option<String> {
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, process_id);
        if process.is_null() {
            return None;
        }

        let mut buffer = vec![0u16; 32_768];
        let mut length = buffer.len() as u32;
        let success = QueryFullProcessImageNameW(process, 0, buffer.as_mut_ptr(), &mut length);
        CloseHandle(process);
        if success == 0 || length == 0 {
            return None;
        }
        Some(String::from_utf16_lossy(&buffer[..length as usize]))
    }
}

fn same_process(hwnd: HWND, target_exe_path: &str) -> bool {
    let mut process_id = 0u32;
    unsafe { GetWindowThreadProcessId(hwnd, &mut process_id) };
    process_id != 0
        && process_image_path(process_id)
            .is_some_and(|path| path.eq_ignore_ascii_case(target_exe_path))
}

/// Resolve a selected top-level window again at start time; stored HWND values are never trusted.
pub fn resolve_background_target(target_exe_path: &str, target_title: Option<&str>) -> Result<isize, String> {
    let hwnd = find_target_window(target_exe_path, target_title)
        .ok_or_else(|| "The selected target window is no longer available.".to_string())?;
    if unsafe { IsWindow(hwnd) } == 0 {
        return Err("The selected target window is no longer valid.".into());
    }
    Ok(hwnd as isize)
}

/// Send a key message to the selected window without changing foreground focus.
/// Some applications, especially games using Raw Input/DirectInput, ignore these messages.
pub fn post_background_key(hwnd_value: isize, virtual_key: u16, key_up: bool) -> Result<(), String> {
    let hwnd = hwnd_value as HWND;
    if unsafe { IsWindow(hwnd) } == 0 {
        return Err("The selected target window was closed.".into());
    }
    let message = if key_up { WM_KEYUP } else { WM_KEYDOWN };
    let lparam = if key_up { 0xC000_0001u32 as isize } else { 1isize };
    let posted = unsafe { PostMessageW(hwnd, message, virtual_key as usize, lparam) };
    if posted == 0 {
        return Err("Windows rejected background keyboard input for the selected window.".into());
    }
    Ok(())
}

/// Post a client-area mouse-move message near the center of the selected window.
pub fn post_background_mouse_move(hwnd_value: isize, dx: i32, dy: i32) -> Result<(), String> {
    let hwnd = hwnd_value as HWND;
    if unsafe { IsWindow(hwnd) } == 0 {
        return Err("The selected target window was closed.".into());
    }
    let mut rect: RECT = unsafe { std::mem::zeroed() };
    if unsafe { GetClientRect(hwnd, &mut rect) } == 0 {
        return Err("Could not read the selected window's client area.".into());
    }
    let width = (rect.right - rect.left).max(1);
    let height = (rect.bottom - rect.top).max(1);
    let x = (width / 2 + dx).clamp(0, width - 1).min(0x7fff) as u32;
    let y = (height / 2 + dy).clamp(0, height - 1).min(0x7fff) as u32;
    let packed = ((y & 0xffff) << 16) | (x & 0xffff);
    let posted = unsafe { PostMessageW(hwnd, WM_MOUSEMOVE, 0, packed as isize) };
    if posted == 0 {
        return Err("Windows rejected background mouse input for the selected window.".into());
    }
    Ok(())
}

fn find_target_window(target_exe_path: &str, target_title: Option<&str>) -> Option<HWND> {
    let windows = list_open_windows();
    let matches = windows
        .iter()
        .filter(|window| window.executable_path.eq_ignore_ascii_case(target_exe_path))
        .collect::<Vec<_>>();

    if let Some(title) = target_title.filter(|title| !title.is_empty()) {
        return matches
            .iter()
            .find(|window| window.title == title)
            .map(|window| window.window_id as usize as HWND);
    }

    if matches.len() == 1 {
        return matches.first().map(|window| window.window_id as usize as HWND);
    }
    None
}

fn foreground_matches(target_exe_path: &str, target_title: Option<&str>) -> bool {
    let foreground = unsafe { GetForegroundWindow() };
    if foreground.is_null() || !same_process(foreground, target_exe_path) {
        return false;
    }
    target_title
        .filter(|title| !title.is_empty())
        .is_none_or(|title| read_window_title(foreground).as_deref() == Some(title))
}

fn activate_target_window(target_exe_path: &str, target_title: Option<&str>) -> Result<(), String> {
    let target = find_target_window(target_exe_path, target_title)
        .ok_or_else(|| "The selected target window is no longer available.".to_string())?;

    // Windows may deny foreground activation to background processes. Do not bypass
    // the operating system's foreground-lock policy; stop instead of sending input elsewhere.
    unsafe {
        ShowWindow(target, SW_RESTORE);
        SetForegroundWindow(target);
    }
    thread::sleep(Duration::from_millis(35));

    if foreground_matches(target_exe_path, target_title) {
        Ok(())
    } else {
        Err("Windows blocked the focus switch. Playback was stopped for safety.".to_string())
    }
}

/// Focus the selected app once before playback starts. This also lets the Play button
/// activate the target even though clicking it first foregrounds the im-afk window.
pub fn prepare_playback_target(
    mode: &str,
    target_exe_path: Option<&str>,
    target_title: Option<&str>,
) -> Result<(), String> {
    if mode == "disabled" {
        return Ok(());
    }
    if !matches!(mode, "stop" | "keep") {
        return Err("Unknown window focus mode.".to_string());
    }
    let target_exe_path = target_exe_path
        .filter(|path| !path.trim().is_empty())
        .ok_or_else(|| "Choose a target window before enabling window focus control.".to_string())?;
    if foreground_matches(target_exe_path, target_title) {
        return Ok(());
    }
    activate_target_window(target_exe_path, target_title)
}

/// Enforce the selected focus policy while playback is running.
pub fn enforce_playback_focus(
    mode: &str,
    target_exe_path: Option<&str>,
    target_title: Option<&str>,
) -> Result<(), String> {
    if mode == "disabled" {
        return Ok(());
    }
    if !matches!(mode, "stop" | "keep") {
        return Err("Unknown window focus mode.".to_string());
    }

    let target_exe_path = target_exe_path
        .filter(|path| !path.trim().is_empty())
        .ok_or_else(|| "Choose a target window before enabling window focus control.".to_string())?;

    if foreground_matches(target_exe_path, target_title) {
        return Ok(());
    }

    if mode == "stop" {
        return Err("Playback stopped because the selected window lost focus.".to_string());
    }

    activate_target_window(target_exe_path, target_title)
}
