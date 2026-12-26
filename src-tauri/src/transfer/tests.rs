use super::{read, write};
use crate::model::examples;

/// Written by GulaMacro.
const FROM_PHONE: &str = r#"{
    "format": 1,
    "macros": [{
        "id": "x", "name": "Ingatkan di kantor",
        "triggers": [{"type": "location", "params": {"place": "-6.2,106.8", "radius": "100", "state": "enter"}}],
        "actions": [{"type": "if", "condition": {"type": "battery_level", "params": {"op": "below", "percent": "40"}},
            "then": [{"type": "vibrate", "params": {"millis": "300"}}]}],
        "workspace": "kantor", "masa_depan": true
    }]
}"#;

#[test]
fn reads_what_the_phone_wrote() {
    let macros = read(FROM_PHONE.as_bytes()).unwrap();
    assert_eq!(macros[0].triggers[0].kind, "location");
    assert_eq!(macros[0].actions[0].then[0].kind, "vibrate");
    assert_eq!(macros[0].workspace, None);
}

#[test]
fn everything_read_is_turned_off() {
    assert!(read(FROM_PHONE.as_bytes()).unwrap().iter().all(|found| !found.enabled));
}

#[test]
fn reads_back_its_own_file() {
    let written = write(examples());
    assert!(written.contains("\"format\": 1"));
    let names = |macros: Vec<crate::model::Macro>| {
        macros.into_iter().map(|found| (found.name, found.actions)).collect::<Vec<_>>()
    };
    assert_eq!(names(read(written.as_bytes()).unwrap()), names(examples()));
}

#[test]
fn accepts_a_file_saved_by_notepad() {
    let marked = format!("\u{feff}{FROM_PHONE}");
    assert_eq!(read(marked.as_bytes()).unwrap().len(), 1);
}

#[test]
fn explains_a_file_it_cannot_read() {
    assert!(read(b"bukan json").unwrap_err().contains("bukan cadangan"));
    assert!(read(br#"{"format":2,"macros":[]}"#).unwrap_err().contains("lebih baru"));
    assert!(read(br#"{"format":1,"macros":[]}"#).unwrap_err().contains("kosong"));
}
