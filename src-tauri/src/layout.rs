use crate::engine::Stop;
use crate::say;
use std::{collections::BTreeSet, path::Path, time::Duration};
use windows::{
    Win32::{
        Foundation::{CloseHandle, HWND, LPARAM, RECT, WPARAM},
        Graphics::{
            Dwm::{DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute},
            Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow},
        },
        System::Threading::{
            OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
        },
        UI::WindowsAndMessaging::{
            EnumWindows, GW_OWNER, GWL_EXSTYLE, GetForegroundWindow, GetWindow, GetWindowLongW, GetWindowRect,
            GetWindowTextLengthW, GetWindowThreadProcessId, HWND_TOP, IsIconic, IsWindowVisible, IsZoomed,
            PostMessageW, SW_MAXIMIZE, SW_RESTORE, SWP_NOACTIVATE, SetWindowPos, ShowWindow, WM_CLOSE,
            WS_EX_TOOLWINDOW,
        },
    },
    core::{BOOL, PWSTR},
};

const ATTEMPTS: u32 = 40;
const PAUSE: Duration = Duration::from_millis(250);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Direction {
    Columns,
    Rows,
}

/// The first part takes `percent` of the width or height.
pub fn split(area: Area, direction: Direction, percent: i32) -> (Area, Area) {
    let part = |from: i32, to: i32| from + (to - from) * percent / 100;
    match direction {
        Direction::Columns => {
            let middle = part(area.left, area.right);
            (Area { right: middle, ..area }, Area { left: middle, ..area })
        }
        Direction::Rows => {
            let middle = part(area.top, area.bottom);
            (Area { bottom: middle, ..area }, Area { top: middle, ..area })
        }
    }
}

/// Puts the front window of two programs side by side, after waiting up to ten seconds for them to open.
pub fn arrange(left: &str, right: &str, direction: Direction, percent: i32, stop: &Stop) -> Result<(), String> {
    let mut found = (None, None);
    for _ in 0..ATTEMPTS {
        let windows = open_windows();
        let first = windows.iter().find(|(_, program)| program.eq_ignore_ascii_case(left)).map(|(window, _)| *window);
        let second = windows
            .iter()
            .find(|(window, program)| program.eq_ignore_ascii_case(right) && Some(*window) != first)
            .map(|(window, _)| *window);
        found = (first, second);
        if (first.is_some() && second.is_some()) || stop.wait(PAUSE) {
            break;
        }
    }
    let first = found.0.ok_or_else(|| missing(left))?;
    let second = found.1.ok_or_else(|| missing(right))?;
    let (left_area, right_area) = split(work_area(first)?, direction, percent);
    place(second, right_area).map_err(|error| stuck(right, error))?;
    place(first, left_area).map_err(|error| stuck(left, error))
}

/// Makes the front window of the program fill the screen.
pub fn maximize(program: &str, stop: &Stop) -> Result<(), String> {
    for _ in 0..ATTEMPTS {
        if let Some(window) = windows_of(program).first() {
            let _ = unsafe { ShowWindow(*window, SW_MAXIMIZE) };
            return Ok(());
        }
        if stop.wait(PAUSE) {
            break;
        }
    }
    Err(missing(program))
}

/// Asks every window of the program to close, so that it can still offer to save. One that is not open is fine.
pub fn close(program: &str) {
    for window in windows_of(program) {
        let _ = unsafe { PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0)) };
    }
}

fn windows_of(program: &str) -> Vec<HWND> {
    let windows = open_windows().into_iter().filter(|(_, name)| name.eq_ignore_ascii_case(program));
    windows.map(|(window, _)| window).collect()
}

/// The program the user is working in.
pub fn front_program() -> Option<String> {
    program(unsafe { GetForegroundWindow() })
}

fn missing(program: &str) -> String {
    say!("Jendela {program} tidak ditemukan", "No window of {program} was found")
}

fn stuck(program: &str, error: windows::core::Error) -> String {
    say!("Jendela {} tidak bisa digeser: {}", "The window of {} cannot be moved: {}", program, error.message())
}

/// The programs that have a window open.
pub fn open_programs() -> BTreeSet<String> {
    open_windows().into_iter().map(|(_, program)| program).collect()
}

/// Front to back, with the file name of the program behind each window.
fn open_windows() -> Vec<(HWND, String)> {
    unsafe extern "system" fn collect(window: HWND, list: LPARAM) -> BOOL {
        let list = unsafe { &mut *(list.0 as *mut Vec<HWND>) };
        list.push(window);
        true.into()
    }
    let mut windows: Vec<HWND> = Vec::new();
    let _ = unsafe { EnumWindows(Some(collect), LPARAM(&raw mut windows as isize)) };
    windows
        .into_iter()
        .filter(|window| is_app_window(*window))
        .filter_map(|window| Some((window, program(window)?)))
        .collect()
}

fn is_app_window(window: HWND) -> bool {
    let mut cloaked = 0u32;
    unsafe {
        let _ = DwmGetWindowAttribute(window, DWMWA_CLOAKED, (&raw mut cloaked).cast(), size_of::<u32>() as u32);
        IsWindowVisible(window).as_bool()
            && cloaked == 0
            && GetWindowTextLengthW(window) > 0
            && GetWindow(window, GW_OWNER).is_err()
            && GetWindowLongW(window, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 == 0
    }
}

fn program(window: HWND) -> Option<String> {
    let mut path = [0u16; 1024];
    let mut length = path.len() as u32;
    unsafe {
        let mut id = 0;
        GetWindowThreadProcessId(window, Some(&mut id));
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id).ok()?;
        let read = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()), &mut length);
        let _ = CloseHandle(process);
        read.ok()?;
    }
    let path = String::from_utf16_lossy(&path[..length as usize]);
    Some(Path::new(&path).file_name()?.to_string_lossy().into_owned())
}

fn work_area(window: HWND) -> Result<Area, String> {
    let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    let read = unsafe { GetMonitorInfoW(MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST), &mut info) };
    let RECT { left, top, right, bottom } = info.rcWork;
    read.as_bool()
        .then_some(Area { left, top, right, bottom })
        .ok_or_else(|| say!("Ukuran layar tidak terbaca", "The size of the screen is unknown"))
}

fn place(window: HWND, area: Area) -> windows::core::Result<()> {
    unsafe {
        if IsIconic(window).as_bool() || IsZoomed(window).as_bool() {
            let _ = ShowWindow(window, SW_RESTORE);
        }
        // Twice: moving to a screen with another scale changes the size of the invisible border.
        for _ in 0..2 {
            let (mut outer, mut visible) = (RECT::default(), RECT::default());
            GetWindowRect(window, &mut outer)?;
            let size = size_of::<RECT>() as u32;
            DwmGetWindowAttribute(window, DWMWA_EXTENDED_FRAME_BOUNDS, (&raw mut visible).cast(), size)?;
            let left = area.left - (visible.left - outer.left);
            let top = area.top - (visible.top - outer.top);
            let right = area.right + (outer.right - visible.right);
            let bottom = area.bottom + (outer.bottom - visible.bottom);
            SetWindowPos(window, Some(HWND_TOP), left, top, right - left, bottom - top, SWP_NOACTIVATE)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
