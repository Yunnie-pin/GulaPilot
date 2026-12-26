use super::{Entry, LIMIT, add};
use crate::engine::Progress;

fn entry(at: u64) -> Entry {
    let result = Progress::Failed { action: "open".into(), reason: "rusak".into() };
    Entry { at, id: "m".into(), name: "Contoh".into(), trigger: Some("hotkey".into()), detail: None, millis: 5, result }
}

#[test]
fn keeps_the_newest_first_and_drops_the_oldest() {
    let mut entries = Vec::new();
    for at in 0..LIMIT as u64 + 5 {
        add(&mut entries, entry(at));
    }
    assert_eq!(entries.len(), LIMIT);
    assert_eq!(entries[0].at, LIMIT as u64 + 4);
}

#[test]
fn reads_back_what_it_writes() {
    let text = serde_json::to_string(&entry(1)).unwrap();
    assert!(text.contains(r#""state":"failed""#));
    assert_eq!(serde_json::from_str::<Entry>(&text).unwrap(), entry(1));
}
