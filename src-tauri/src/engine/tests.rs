use super::{Engine, Progress, Report, Stop, World};
use crate::{
    model::{Action, Macro, Step},
    params::Params,
};
use std::{
    sync::{
        Arc, Mutex,
        mpsc::{Receiver, channel},
    },
    time::Duration,
};

#[derive(Default)]
struct Recorder {
    done: Done,
    paused: bool,
}

impl World for Recorder {
    fn is_paused(&self) -> bool {
        self.paused
    }

    fn values(&self) -> Params {
        Params::from([("nama".into(), "Gula".into())])
    }

    fn holds(&self, condition: &Step) -> Result<bool, String> {
        match condition.kind.as_str() {
            "ya" => Ok(true),
            "tidak" => Ok(false),
            _ => Err("tidak dikenal".into()),
        }
    }

    fn perform(&self, kind: &str, params: &Params, stop: &Stop) -> Result<(), String> {
        if kind == "gagal" {
            return Err("rusak".into());
        }
        if kind == "tunggu" {
            stop.wait(Duration::from_millis(params["millis"].parse().unwrap()));
        }
        self.done.lock().unwrap().push(params.get("title").cloned().unwrap_or_default());
        Ok(())
    }
}

type Done = Arc<Mutex<Vec<String>>>;
type Results = Receiver<(String, Progress)>;

fn engine(macros: Vec<Macro>) -> (Arc<Engine<Recorder>>, Done, Results) {
    let (send, results) = channel();
    let world = Recorder::default();
    let done = world.done.clone();
    let engine = Engine::new(
        world,
        move || macros.clone(),
        move |report: Report| {
            let _ = send.send((report.found.id.clone(), report.progress));
        },
    );
    (engine, done, results)
}

fn key() -> Step {
    Step::new("hotkey", &[("keys", "Ctrl+Alt+K")])
}

fn note(title: &str) -> Action {
    Action::new("notify", &[("title", title)])
}

fn sample(actions: Vec<Action>) -> Macro {
    Macro::new("m", "Contoh", vec![key()], vec![], actions)
}

fn next(results: &Results) -> Progress {
    results.recv_timeout(Duration::from_secs(3)).unwrap().1
}

fn finish(results: &Results) -> Progress {
    loop {
        let progress = next(results);
        if progress != Progress::Running {
            return progress;
        }
    }
}

#[test]
fn runs_the_actions_in_order_with_their_values() {
    let (engine, done, results) = engine(vec![sample(vec![note("{nama}"), note("{trigger.path}")])]);
    engine.fire(&key(), Params::from([("path".into(), "a.pdf".into())]));
    assert_eq!(next(&results), Progress::Running);
    assert_eq!(next(&results), Progress::Completed);
    assert_eq!(*done.lock().unwrap(), ["Gula", "a.pdf"]);
}

#[test]
fn ignores_other_triggers_and_macros_that_are_off() {
    let off = Macro { enabled: false, ..sample(vec![note("a")]) };
    let (engine, _, results) = engine(vec![off]);
    engine.fire(&key(), Params::new());
    engine.fire(&Step::new("hotkey", &[("keys", "Ctrl+Alt+J")]), Params::new());
    assert!(results.recv_timeout(Duration::from_millis(200)).is_err());
}

#[test]
fn skips_when_a_condition_does_not_hold_or_cannot_be_checked() {
    for kind in ["tidak", "aneh"] {
        let sample = Macro { constraints: vec![Step::new("ya", &[]), Step::new(kind, &[])], ..sample(vec![note("a")]) };
        let (engine, done, results) = engine(vec![sample]);
        engine.fire(&key(), Params::new());
        assert_eq!(next(&results), Progress::Skipped { condition: kind.into() });
        assert!(done.lock().unwrap().is_empty());
    }
}

#[test]
fn follows_the_right_branch() {
    let branch = |kind| Action::when(Step::new(kind, &[]), vec![note("maka")], vec![note("kalau tidak")]);
    let (engine, done, results) = engine(vec![sample(vec![branch("ya"), branch("tidak"), note("akhir")])]);
    engine.fire(&key(), Params::new());
    assert_eq!(finish(&results), Progress::Completed);
    assert_eq!(*done.lock().unwrap(), ["maka", "kalau tidak", "akhir"]);
}

#[test]
fn a_branch_that_cannot_be_checked_fails() {
    let (engine, done, results) =
        engine(vec![sample(vec![Action::when(Step::new("aneh", &[]), vec![note("a")], vec![note("b")])])]);
    engine.fire(&key(), Params::new());
    assert!(matches!(finish(&results), Progress::Failed { action, .. } if action == "if"));
    assert!(done.lock().unwrap().is_empty());
}

#[test]
fn stops_at_the_first_failure() {
    let (engine, done, results) = engine(vec![sample(vec![note("a"), Action::new("gagal", &[]), note("b")])]);
    engine.fire(&key(), Params::new());
    assert_eq!(finish(&results), Progress::Failed { action: "gagal".into(), reason: "rusak".into() });
    assert_eq!(*done.lock().unwrap(), ["a"]);
}

#[test]
fn a_running_macro_skips_a_second_shortcut() {
    let (engine, _, results) = engine(vec![sample(vec![Action::new("tunggu", &[("millis", "300")])])]);
    engine.fire(&key(), Params::new());
    engine.fire(&key(), Params::new());
    assert_eq!(
        [next(&results), next(&results), next(&results)],
        [Progress::Running, Progress::Busy, Progress::Completed]
    );
}

#[test]
fn every_new_file_gets_its_turn() {
    let trigger = Step::new("file_added", &[]);
    let wait = Action::new("tunggu", &[("millis", "20"), ("title", "{trigger.path}")]);
    let (engine, done, results) = engine(vec![Macro { triggers: vec![trigger.clone()], ..sample(vec![wait]) }]);
    for path in ["a", "b", "c"] {
        engine.fire(&trigger, Params::from([("path".into(), path.into())]));
    }
    for _ in 0..3 {
        assert_eq!(finish(&results), Progress::Completed);
    }
    assert_eq!(*done.lock().unwrap(), ["a", "b", "c"]);
}

#[test]
fn stop_ends_the_wait_and_the_rest() {
    let (engine, done, results) = engine(vec![sample(vec![Action::new("tunggu", &[("millis", "60000")]), note("b")])]);
    engine.fire(&key(), Params::new());
    assert_eq!(next(&results), Progress::Running);
    engine.stop_all();
    assert_eq!(next(&results), Progress::Stopped);
    assert!(!done.lock().unwrap().contains(&"b".into()));
}

#[test]
fn a_macro_that_keeps_starting_is_held_back() {
    let trigger = Step::new("file_added", &[]);
    let (engine, _, results) = engine(vec![Macro { triggers: vec![trigger.clone()], ..sample(vec![note("a")]) }]);
    for _ in 0..101 {
        engine.fire(&trigger, Params::new());
    }
    for _ in 0..100 {
        assert_eq!(finish(&results), Progress::Completed);
    }
    assert!(matches!(finish(&results), Progress::Failed { action, .. } if action.is_empty()));
}

#[test]
fn a_test_run_ignores_the_switch_and_the_conditions() {
    let sample = Macro { enabled: false, constraints: vec![Step::new("tidak", &[])], ..sample(vec![note("a")]) };
    let (engine, _, results) = engine(vec![]);
    engine.run_now(sample.clone());
    assert_eq!(finish(&results), Progress::Completed);
}

#[test]
fn starts_nothing_while_paused() {
    let (send, results) = channel();
    let found = sample(vec![note("a")]);
    let world = Recorder { paused: true, ..Recorder::default() };
    let engine =
        Engine::new(world, move || vec![found.clone()], move |report: Report| drop(send.send(report.progress)));
    engine.fire(&key(), Params::new());
    let progress = results.recv_timeout(Duration::from_secs(3)).unwrap();
    assert_eq!(progress, Progress::Skipped { condition: "paused".into() });
}

#[test]
fn tells_what_started_the_run_and_how_long_it_took() {
    let (send, results) = channel();
    let found = sample(vec![Action::new("tunggu", &[("millis", "50")])]);
    let report = move |report: Report| {
        let kind = report.trigger.map(|trigger| trigger.kind.clone());
        drop(send.send((kind, report.values.clone(), report.time, report.progress)));
    };
    let engine = Engine::new(Recorder::default(), move || vec![found.clone()], report);
    engine.fire(&key(), Params::from([("name".into(), "a.pdf".into())]));
    results.recv_timeout(Duration::from_secs(3)).unwrap();
    let (kind, values, time, progress) = results.recv_timeout(Duration::from_secs(3)).unwrap();
    assert_eq!((kind.as_deref(), values["trigger.name"].as_str()), (Some("hotkey"), "a.pdf"));
    assert_eq!(progress, Progress::Completed);
    assert!(time >= Duration::from_millis(50));
}

#[test]
fn a_file_name_cannot_add_to_a_command() {
    let command = Action::new("run_command", &[("command", "type \"{trigger.name}\"")]);
    let (engine, done, results) = engine(vec![sample(vec![command])]);
    engine.fire(&key(), Params::from([("name".into(), "a & del b.pdf".into())]));
    assert!(matches!(finish(&results), Progress::Failed { action, .. } if action == "run_command"));
    assert!(done.lock().unwrap().is_empty());
}
