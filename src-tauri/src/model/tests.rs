use super::{Macro, examples};

const PHONE_MACRO: &str = r#"{"id":"a1","name":"Malam","triggers":[{"type":"time","params":{"time":"22:00"}}],"actions":[{"type":"if","condition":{"type":"battery_level","params":{"op":"below","percent":"40"}},"then":[{"type":"notify","params":{"title":"Isi daya"}}]}]}"#;

#[test]
fn reads_and_writes_a_gulamacro_macro_unchanged() {
    let read: Macro = serde_json::from_str(PHONE_MACRO).unwrap();
    assert!(read.enabled);
    assert_eq!(serde_json::to_string(&read).unwrap(), PHONE_MACRO);
}

#[test]
fn ignores_fields_from_a_newer_version() {
    let text = PHONE_MACRO.replacen('{', r#"{"baru":[1],"#, 1);
    assert!(serde_json::from_str::<Macro>(&text).is_ok());
}

#[test]
fn examples_start_turned_off() {
    assert_eq!(examples().len(), 3);
    assert!(examples().iter().all(|example| !example.enabled));
}
