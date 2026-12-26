use super::{key_code, parse, strokes};
use windows::Win32::UI::Input::KeyboardAndMouse::{VIRTUAL_KEY, VK_CONTROL, VK_LWIN, VK_RETURN, VK_SHIFT, VK_UP};

#[test]
fn reads_the_keys_the_window_records() {
    assert_eq!(parse("Ctrl+Shift+C").unwrap(), [VK_CONTROL, VK_SHIFT, VIRTUAL_KEY(b'C'.into())]);
    assert_eq!(parse("Enter").unwrap(), [VK_RETURN]);
    assert_eq!(parse("Super+ArrowUp").unwrap(), [VK_LWIN, VK_UP]);
    assert_eq!(key_code("F12").unwrap().0, 0x7b);
    assert_eq!(key_code("Numpad3").unwrap().0, 0x63);
    assert!(parse("Ctrl+").is_err());
    assert!(parse("Ctrl+Nothing").unwrap_err().contains("Nothing"));
}

#[test]
fn types_every_character_down_and_up() {
    // "é" is one unit, the emoji two, and the line break a real Enter.
    assert_eq!(strokes("aé").len(), 4);
    assert_eq!(strokes("\u{1f600}").len(), 4);
    assert_eq!(strokes("a\r\nb").len(), 6);
}
