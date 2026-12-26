use crate::{engine::Stop, say};
use std::time::Duration;
use windows::Win32::UI::Input::KeyboardAndMouse::*;

const RELEASE_ATTEMPTS: u32 = 60;
const RELEASE_PAUSE: Duration = Duration::from_millis(50);

/// Programs drop keys that arrive faster than they read them.
const CHUNK: usize = 20;
const CHUNK_PAUSE: Duration = Duration::from_millis(10);

const MODIFIERS: [VIRTUAL_KEY; 5] = [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN];

/// Without this mark, Windows takes these for the keys of the number pad.
const EXTENDED: [VIRTUAL_KEY; 12] =
    [VK_LWIN, VK_UP, VK_DOWN, VK_LEFT, VK_RIGHT, VK_HOME, VK_END, VK_PRIOR, VK_NEXT, VK_INSERT, VK_DELETE, VK_SNAPSHOT];

/// The key behind the name a browser gives it, without "Key" and "Digit".
pub fn key_code(name: &str) -> Option<VIRTUAL_KEY> {
    let number = |prefix: &str| name.strip_prefix(prefix).and_then(|number| number.parse::<u16>().ok());
    if let [letter @ (b'A'..=b'Z' | b'0'..=b'9')] = name.as_bytes() {
        return Some(VIRTUAL_KEY(u16::from(*letter)));
    }
    if let Some(number @ 1..=24) = number("F") {
        return Some(VIRTUAL_KEY(VK_F1.0 + number - 1));
    }
    if let Some(number @ 0..=9) = number("Numpad") {
        return Some(VIRTUAL_KEY(VK_NUMPAD0.0 + number));
    }
    Some(match name {
        "Ctrl" => VK_CONTROL,
        "Alt" => VK_MENU,
        "Shift" => VK_SHIFT,
        "Super" => VK_LWIN,
        "Enter" | "NumpadEnter" => VK_RETURN,
        "Tab" => VK_TAB,
        "Space" => VK_SPACE,
        "Backspace" => VK_BACK,
        "Delete" => VK_DELETE,
        "Insert" => VK_INSERT,
        "Escape" => VK_ESCAPE,
        "Home" => VK_HOME,
        "End" => VK_END,
        "PageUp" => VK_PRIOR,
        "PageDown" => VK_NEXT,
        "ArrowUp" => VK_UP,
        "ArrowDown" => VK_DOWN,
        "ArrowLeft" => VK_LEFT,
        "ArrowRight" => VK_RIGHT,
        "PrintScreen" => VK_SNAPSHOT,
        "Minus" => VK_OEM_MINUS,
        "Equal" => VK_OEM_PLUS,
        "Comma" => VK_OEM_COMMA,
        "Period" => VK_OEM_PERIOD,
        "Semicolon" => VK_OEM_1,
        "Slash" => VK_OEM_2,
        "Backquote" => VK_OEM_3,
        "BracketLeft" => VK_OEM_4,
        "Backslash" => VK_OEM_5,
        "BracketRight" => VK_OEM_6,
        "Quote" => VK_OEM_7,
        "NumpadAdd" => VK_ADD,
        "NumpadSubtract" => VK_SUBTRACT,
        "NumpadMultiply" => VK_MULTIPLY,
        "NumpadDivide" => VK_DIVIDE,
        "NumpadDecimal" => VK_DECIMAL,
        "MediaPlayPause" => VK_MEDIA_PLAY_PAUSE,
        "MediaTrackNext" => VK_MEDIA_NEXT_TRACK,
        "MediaTrackPrevious" => VK_MEDIA_PREV_TRACK,
        _ => return None,
    })
}

pub fn parse(keys: &str) -> Result<Vec<VIRTUAL_KEY>, String> {
    let unknown = |name: &str| say!("Tombol '{name}' tidak dikenal", "Unknown key '{name}'");
    keys.split('+').map(|name| key_code(name.trim()).ok_or_else(|| unknown(name))).collect()
}

fn stroke(key: VIRTUAL_KEY, unit: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    let extended = if EXTENDED.contains(&key) { KEYEVENTF_EXTENDEDKEY } else { KEYBD_EVENT_FLAGS(0) };
    let ki = KEYBDINPUT { wVk: key, wScan: unit, dwFlags: flags | extended, ..Default::default() };
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki } }
}

/// Characters go in as they are, whatever the layout of the keyboard; a line break is the Enter key.
fn strokes(text: &str) -> Vec<INPUT> {
    let text = text.replace("\r\n", "\n");
    let press = |unit: u16| {
        let (key, unit, flags) = match unit {
            0x0a => (VK_RETURN, 0, KEYBD_EVENT_FLAGS(0)),
            0x09 => (VK_TAB, 0, KEYBD_EVENT_FLAGS(0)),
            unit => (VIRTUAL_KEY(0), unit, KEYEVENTF_UNICODE),
        };
        [stroke(key, unit, flags), stroke(key, unit, flags | KEYEVENTF_KEYUP)]
    };
    text.encode_utf16().flat_map(press).collect()
}

pub fn type_text(text: &str, stop: &Stop) -> Result<(), String> {
    wait_for_release(stop)?;
    for chunk in strokes(text).chunks(CHUNK) {
        send(chunk)?;
        if stop.wait(CHUNK_PAUSE) {
            break;
        }
    }
    Ok(())
}

pub fn press(keys: &str, stop: &Stop) -> Result<(), String> {
    let keys = parse(keys)?;
    wait_for_release(stop)?;
    let down = keys.iter().map(|key| stroke(*key, 0, KEYBD_EVENT_FLAGS(0)));
    let up = keys.iter().rev().map(|key| stroke(*key, 0, KEYEVENTF_KEYUP));
    send(&down.chain(up).collect::<Vec<_>>())
}

/// The shortcut that started the macro may still be held, and would turn a letter into another shortcut.
fn wait_for_release(stop: &Stop) -> Result<(), String> {
    let is_held = || MODIFIERS.iter().any(|key| unsafe { GetAsyncKeyState(key.0.into()) } < 0);
    for _ in 0..RELEASE_ATTEMPTS {
        if !is_held() || stop.wait(RELEASE_PAUSE) {
            return Ok(());
        }
    }
    Err(say!("Tombol Ctrl, Alt, Shift, atau Win masih ditekan", "Ctrl, Alt, Shift or Win is still held down"))
}

fn send(strokes: &[INPUT]) -> Result<(), String> {
    let sent = unsafe { SendInput(strokes, size_of::<INPUT>() as i32) };
    (sent as usize == strokes.len())
        .then_some(())
        .ok_or_else(|| say!("Windows menolak ketikan ini", "Windows refused this typing"))
}

#[cfg(test)]
mod tests;
