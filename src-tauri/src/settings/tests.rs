use super::{STARTUP, Settings, Theme, start_with_windows, starts_with_windows};

#[test]
fn fills_in_settings_from_an_older_version() {
    let settings: Settings = serde_json::from_str(r#"{"theme":"dark"}"#).unwrap();
    assert_eq!(settings.theme, Theme::Dark);
    assert!(settings.pause_in_full_screen && settings.notify_failures);
}

#[test]
fn turns_starting_with_windows_on_and_off() {
    let name = "GulaPilot-test";
    start_with_windows(name, true).unwrap();
    assert!(starts_with_windows(name));
    start_with_windows(name, false).unwrap();
    start_with_windows(name, false).unwrap();
    assert!(!starts_with_windows(name));
}

#[test]
fn a_copy_in_another_folder_does_not_count_as_starting() {
    let name = "GulaPilot-test-moved";
    let key = windows_registry::CURRENT_USER.create(STARTUP).unwrap();
    key.set_string(name, "\"C:\\Lama\\gulapilot.exe\" --tray").unwrap();
    assert!(!starts_with_windows(name));
    start_with_windows(name, false).unwrap();
    assert!(key.get_string(name).is_ok(), "the entry of another copy is left alone");
    start_with_windows(name, true).unwrap();
    assert!(starts_with_windows(name));
    start_with_windows(name, false).unwrap();
    assert!(key.get_string(name).is_err());
}
