use super::Desktop;
use crate::{
    engine::{Stop, World},
    params::Params,
    settings::Settings,
    store::Stored,
};
use std::{fs, sync::Arc};
use tempfile::{TempDir, tempdir};

fn desktop() -> (Desktop, TempDir) {
    let dir = tempdir().unwrap();
    let variables = Arc::new(Stored::open(dir.path().join("variables.json"), Params::new).unwrap());
    let settings = Arc::new(Stored::open(dir.path().join("settings.json"), Settings::default).unwrap());
    (Desktop { app_id: "gulapilot.test".into(), places: Params::new(), variables, settings }, dir)
}

fn perform(desktop: &Desktop, kind: &str, pairs: &[(&str, &str)]) -> Result<(), String> {
    let params = pairs.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect();
    desktop.perform(kind, &params, &Stop::default())
}

#[test]
fn counts_up_from_nothing() {
    let (desktop, _dir) = desktop();
    for _ in 0..2 {
        perform(&desktop, "increment_variable", &[("name", "total"), ("by", "3")]).unwrap();
    }
    assert_eq!(desktop.values()["total"], "6");
}

#[test]
fn never_counts_with_text() {
    let (desktop, _dir) = desktop();
    perform(&desktop, "set_variable", &[("name", "mode"), ("value", "work")]).unwrap();
    assert!(perform(&desktop, "increment_variable", &[("name", "mode"), ("by", "1")]).is_err());
    assert_eq!(desktop.values()["mode"], "work");
}

#[test]
fn moves_the_file_of_the_trigger() {
    let (desktop, dir) = desktop();
    let file = dir.path().join("a.pdf");
    fs::write(&file, "content").unwrap();
    let to = dir.path().join("Documents");
    perform(&desktop, "move_file", &[("file", file.to_str().unwrap()), ("to", to.to_str().unwrap())]).unwrap();
    assert!(to.join("a.pdf").exists());
}

#[test]
fn explains_a_test_run_without_a_file() {
    let (desktop, _dir) = desktop();
    let error = perform(&desktop, "move_file", &[("file", "{trigger.path}"), ("to", "x")]).unwrap_err();
    assert!(error.contains("from its trigger"));
}

#[test]
fn refuses_actions_that_only_exist_on_a_phone() {
    let (desktop, _dir) = desktop();
    assert!(perform(&desktop, "vibrate", &[]).is_err());
}

#[test]
fn knows_the_default_browser() {
    let (desktop, _dir) = desktop();
    assert!(desktop.values()["browser"].to_lowercase().ends_with(".exe"));
}
