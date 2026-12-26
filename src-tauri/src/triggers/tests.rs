use super::{charger_events, drive_events, follow, level_events, program_events, watch};
use crate::{
    battery::Threshold,
    engine::{Engine, Report, Stop, World},
    files,
    model::{Action, Macro, Step},
    params::Params,
};
use std::{
    collections::BTreeSet,
    fs::{self, File},
    io::Write,
    sync::{
        Arc, Mutex,
        mpsc::{Receiver, Sender, channel},
    },
    thread,
    time::Duration,
};
use tempfile::tempdir;

struct Names(Sender<String>);

impl World for Names {
    fn values(&self) -> Params {
        Params::new()
    }

    fn holds(&self, _: &Step) -> Result<bool, String> {
        Ok(true)
    }

    fn perform(&self, _: &str, params: &Params, _: &Stop) -> Result<(), String> {
        self.0.send(params["name"].clone()).map_err(|error| error.to_string())
    }
}

/// Sends the "name" that `value` turns into each time the trigger fires.
fn listener(trigger: &Step, value: &str) -> (Arc<Engine<Names>>, Receiver<String>) {
    let (send, names) = channel();
    let found = Macro::new("m", "Contoh", vec![trigger.clone()], vec![], vec![Action::new("x", &[("name", value)])]);
    (Engine::new(Names(send), move || vec![found.clone()], |_: Report| {}), names)
}

#[test]
fn hears_a_finished_download_once() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("old.pdf"), "already here").unwrap();
    let trigger = Step::new("file_added", &[("folder", dir.path().to_str().unwrap()), ("pattern", "*.pdf")]);
    let (engine, names) = listener(&trigger, "{trigger.name}");
    let _watcher = watch(&engine, &trigger, &trigger.params).unwrap();

    let partial = dir.path().join("a.pdf.crdownload");
    fs::write(&partial, "content").unwrap();
    fs::rename(&partial, dir.path().join("a.pdf")).unwrap();
    assert_eq!(names.recv_timeout(Duration::from_secs(3)).unwrap(), "a.pdf");

    let mut slow = File::create(dir.path().join("b.pdf")).unwrap();
    slow.write_all(b"separuh").unwrap();
    thread::sleep(Duration::from_millis(700));
    assert!(names.try_recv().is_err());
    drop(slow);
    assert_eq!(names.recv_timeout(Duration::from_secs(3)).unwrap(), "b.pdf");
    assert!(names.recv_timeout(Duration::from_millis(700)).is_err());
}

#[test]
fn explains_a_missing_folder() {
    let trigger = Step::new("file_added", &[("folder", "C:\\gulapilot-missing")]);
    let (engine, _names) = listener(&trigger, "{trigger.name}");
    assert!(watch(&engine, &trigger, &trigger.params).unwrap_err().contains("gulapilot-missing"));
}

#[test]
fn hears_the_battery_run_low() {
    let trigger = Step::new("battery_level", &[("op", "below"), ("percent", "20")]);
    let (engine, percents) = listener(&trigger, "{trigger.percent}");
    let readings = Mutex::new(vec![18, 19, 25]);
    let read = move || readings.lock().unwrap().pop();
    let levels = vec![(trigger.clone(), Threshold::new(&trigger.params).unwrap())];
    let events = move |before: &i64, after: &i64| level_events(&levels, *before, *after);
    let _listening = follow(&engine, Duration::from_millis(10), None, read, events);
    assert_eq!(percents.recv_timeout(Duration::from_secs(3)).unwrap(), "19");
    assert!(percents.recv_timeout(Duration::from_millis(200)).is_err());
}

#[test]
fn notices_programs_that_open_and_close() {
    let state = |state| Step::new("program", &[("program", "zoom.exe"), ("state", state)]);
    let wanted = [(state("opened"), "zoom.exe".to_string(), true), (state("closed"), "zoom.exe".to_string(), false)];
    let (without, with) = (BTreeSet::from(["Code.exe".into()]), BTreeSet::from(["Code.exe".into(), "Zoom.exe".into()]));
    let data = Params::from([("name".into(), "Zoom.exe".into())]);
    assert_eq!(program_events(&wanted, &without, &with), [(state("opened"), data.clone())]);
    assert_eq!(program_events(&wanted, &with, &without), [(state("closed"), data)]);
    assert!(program_events(&wanted, &with, &with).is_empty());
}

#[test]
fn notices_the_charger_and_new_drives() {
    let plugged = Step::new("charging", &[("state", "connected")]);
    let wanted = [(plugged.clone(), true)];
    assert_eq!(charger_events(&wanted, false, true), [(plugged, Params::new())]);
    assert!(charger_events(&wanted, true, false).is_empty() && charger_events(&wanted, true, true).is_empty());

    let added = Step::new("drive", &[("state", "connected")]);
    let events = drive_events(&[(added.clone(), true)], 0b100, 0b1100);
    assert_eq!(events.len(), 1);
    assert_eq!((&events[0].0, events[0].1["path"].as_str()), (&added, "D:\\"));
}

#[test]
fn a_file_we_renamed_is_not_a_new_file() {
    let dir = tempdir().unwrap();
    let trigger = Step::new("file_added", &[("folder", dir.path().to_str().unwrap()), ("pattern", "*.pdf")]);
    let (engine, names) = listener(&trigger, "{trigger.name}");
    let _watcher = watch(&engine, &trigger, &trigger.params).unwrap();
    fs::write(dir.path().join("a.pdf"), "content").unwrap();
    assert_eq!(names.recv_timeout(Duration::from_secs(3)).unwrap(), "a.pdf");
    files::rename(&dir.path().join("a.pdf"), "arsip-a").unwrap();
    assert!(names.recv_timeout(Duration::from_millis(900)).is_err());
}
