use super::{follow_battery, watch};
use crate::{
    battery::Crossing,
    engine::{Engine, Progress, Stop, World},
    model::{Action, Macro, Step},
    params::Params,
};
use std::{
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
    (Engine::new(Names(send), move || vec![found.clone()], |_, _: Progress| {}), names)
}

#[test]
fn hears_a_finished_download_once() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("lama.pdf"), "sudah ada").unwrap();
    let trigger = Step::new("file_added", &[("folder", dir.path().to_str().unwrap()), ("pattern", "*.pdf")]);
    let (engine, names) = listener(&trigger, "{trigger.name}");
    let _watcher = watch(&engine, &trigger, &trigger.params).unwrap();

    let partial = dir.path().join("a.pdf.crdownload");
    fs::write(&partial, "isi").unwrap();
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
    let trigger = Step::new("file_added", &[("folder", "C:\\gulapilot-tidak-ada")]);
    let (engine, _names) = listener(&trigger, "{trigger.name}");
    assert!(watch(&engine, &trigger, &trigger.params).unwrap_err().contains("gulapilot-tidak-ada"));
}

#[test]
fn hears_the_battery_run_low() {
    let trigger = Step::new("battery_level", &[("op", "below"), ("percent", "20")]);
    let (engine, levels) = listener(&trigger, "{trigger.percent}");
    let readings = Mutex::new(vec![18, 19, 25]);
    let read = move || readings.lock().unwrap().pop();
    let crossing = Crossing::new(&trigger.params).unwrap();
    let _listening = follow_battery(&engine, vec![(trigger, crossing)], read, Duration::from_millis(10));
    assert_eq!(levels.recv_timeout(Duration::from_secs(3)).unwrap(), "19");
    assert!(levels.recv_timeout(Duration::from_millis(200)).is_err());
}
