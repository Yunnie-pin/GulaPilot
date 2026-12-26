use crate::{
    model::{Action, IF, Macro, Step},
    params::{Params, substitute},
};
use serde::Serialize;
use std::{
    collections::{HashMap, VecDeque},
    sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError},
    thread,
    time::{Duration, Instant},
};

const RUNS_PER_MINUTE: usize = 100;
const MINUTE: Duration = Duration::from_secs(60);

/// Events that wait for their turn while the macro runs; others are skipped.
const QUEUED: [&str; 1] = ["file_added"];

/// What the engine needs from the computer.
pub trait World: Send + Sync + 'static {
    fn values(&self) -> Params;
    fn holds(&self, condition: &Step) -> Result<bool, String>;
    fn perform(&self, kind: &str, params: &Params, stop: &Stop) -> Result<(), String>;
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Progress {
    Running,
    Completed,
    Skipped { condition: String },
    Busy,
    Stopped,
    Failed { action: String, reason: String },
}

#[derive(Clone, Default)]
pub struct Stop(Arc<(Mutex<bool>, Condvar)>);

impl Stop {
    /// Waits unless the run is stopped, and tells whether it was.
    pub fn wait(&self, time: Duration) -> bool {
        let (stopped, changed) = &*self.0;
        let stopped = lock(stopped);
        *changed.wait_timeout_while(stopped, time, |stopped| !*stopped).unwrap_or_else(PoisonError::into_inner).0
    }

    fn is_set(&self) -> bool {
        *lock(&self.0.0)
    }

    fn set(&self) {
        *lock(&self.0.0) = true;
        self.0.1.notify_all();
    }
}

struct Event {
    trigger: Step,
    values: Params,
}

#[derive(Default)]
struct Run {
    waiting: VecDeque<Event>,
    stop: Stop,
}

enum Turn {
    Now(Stop),
    Later,
    Skipped,
}

type Macros = dyn Fn() -> Vec<Macro> + Send + Sync;
type Report = dyn Fn(&str, Progress) + Send + Sync;

pub struct Engine<W> {
    world: W,
    macros: Box<Macros>,
    report: Box<Report>,
    running: Mutex<HashMap<String, Run>>,
    starts: Mutex<HashMap<String, VecDeque<Instant>>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl<W: World> Engine<W> {
    pub fn new(
        world: W,
        macros: impl Fn() -> Vec<Macro> + Send + Sync + 'static,
        report: impl Fn(&str, Progress) + Send + Sync + 'static,
    ) -> Arc<Self> {
        Arc::new(Self {
            world,
            macros: Box::new(macros),
            report: Box::new(report),
            running: Mutex::default(),
            starts: Mutex::default(),
        })
    }

    /// `data` describes the event, for example "path" for a new file.
    pub fn fire(self: &Arc<Self>, trigger: &Step, data: Params) {
        let values: Params = data.into_iter().map(|(key, value)| (format!("trigger.{key}"), value)).collect();
        for found in (self.macros)().into_iter().filter(|found| starts_on(found, trigger)) {
            // A condition that cannot be checked counts as not met, so a macro never runs by guessing.
            let unmet = found.constraints.iter().find(|condition| !self.holds(condition, &values).unwrap_or(false));
            match unmet {
                Some(condition) => (self.report)(&found.id, Progress::Skipped { condition: condition.kind.clone() }),
                None => self.start(found, Some(Event { trigger: trigger.clone(), values: values.clone() })),
            }
        }
    }

    /// A test run: the switch and the conditions are ignored.
    pub fn run_now(self: &Arc<Self>, id: &str) {
        if let Some(found) = self.find(id) {
            self.start(found, None);
        }
    }

    pub fn stop_all(&self) {
        for run in lock(&self.running).values_mut() {
            run.waiting.clear();
            run.stop.set();
        }
    }

    fn find(&self, id: &str) -> Option<Macro> {
        (self.macros)().into_iter().find(|found| found.id == id)
    }

    fn start(self: &Arc<Self>, found: Macro, event: Option<Event>) {
        let mut values = event.as_ref().map(|event| event.values.clone()).unwrap_or_default();
        let stop = match self.take_turn(&found.id, event) {
            Turn::Now(stop) => stop,
            Turn::Later => return,
            Turn::Skipped => return (self.report)(&found.id, Progress::Busy),
        };
        (self.report)(&found.id, Progress::Running);
        let engine = Arc::clone(self);
        thread::spawn(move || {
            let mut current = Some(found);
            while let Some(found) = current {
                let result = engine.run(&found, &values, &stop);
                (engine.report)(&found.id, result);
                let Some(event) = engine.next_event(&found.id) else { break };
                // The user may have changed or turned off the macro while the event waited.
                current = engine.find(&found.id).filter(|found| starts_on(found, &event.trigger));
                match current {
                    Some(_) => (engine.report)(&found.id, Progress::Running),
                    None => drop(lock(&engine.running).remove(&found.id)),
                }
                values = event.values;
            }
        });
    }

    fn take_turn(&self, id: &str, event: Option<Event>) -> Turn {
        let mut running = lock(&self.running);
        match (running.get_mut(id), event) {
            (None, _) => {
                let run = Run::default();
                let stop = run.stop.clone();
                running.insert(id.into(), run);
                Turn::Now(stop)
            }
            (Some(run), Some(event)) if QUEUED.contains(&event.trigger.kind.as_str()) => {
                run.waiting.push_back(event);
                Turn::Later
            }
            _ => Turn::Skipped,
        }
    }

    /// Ends the run when nothing waits, in one step so that no event slips in between.
    fn next_event(&self, id: &str) -> Option<Event> {
        let mut running = lock(&self.running);
        let event = running.get_mut(id)?.waiting.pop_front();
        if event.is_none() {
            running.remove(id);
        }
        event
    }

    fn run(&self, found: &Macro, values: &Params, stop: &Stop) -> Progress {
        if self.starts_too_often(&found.id) {
            let reason = format!("Berjalan lebih dari {RUNS_PER_MINUTE} kali dalam satu menit, jadi ditahan dulu");
            return Progress::Failed { action: String::new(), reason };
        }
        match self.run_actions(&found.actions, values, stop) {
            _ if stop.is_set() => Progress::Stopped,
            Ok(()) => Progress::Completed,
            Err((action, reason)) => Progress::Failed { action, reason },
        }
    }

    fn starts_too_often(&self, id: &str) -> bool {
        let mut starts = lock(&self.starts);
        let starts = starts.entry(id.into()).or_default();
        while starts.front().is_some_and(|start| start.elapsed() > MINUTE) {
            starts.pop_front();
        }
        let too_often = starts.len() >= RUNS_PER_MINUTE;
        if !too_often {
            starts.push_back(Instant::now());
        }
        too_often
    }

    fn run_actions(&self, actions: &[Action], values: &Params, stop: &Stop) -> Result<(), (String, String)> {
        for action in actions {
            if stop.is_set() {
                break;
            }
            if action.kind == IF {
                // An error here must not count as "no", which would run the wrong branch.
                let condition = action.condition.as_ref().ok_or("Syaratnya belum dipilih".to_string());
                let met = condition.and_then(|condition| self.holds(condition, values));
                let met = met.map_err(|reason| (IF.to_string(), reason))?;
                self.run_actions(if met { &action.then } else { &action.otherwise }, values, stop)?;
            } else {
                let params = substitute(&action.params, &self.all_values(values));
                self.world.perform(&action.kind, &params, stop).map_err(|reason| (action.kind.clone(), reason))?;
            }
        }
        Ok(())
    }

    fn holds(&self, condition: &Step, values: &Params) -> Result<bool, String> {
        let params = substitute(&condition.params, &self.all_values(values));
        self.world.holds(&Step { params, ..condition.clone() })
    }

    fn all_values(&self, values: &Params) -> Params {
        let mut all = self.world.values();
        all.extend(values.clone());
        all
    }
}

fn starts_on(found: &Macro, trigger: &Step) -> bool {
    found.enabled && found.triggers.contains(trigger)
}

#[cfg(test)]
mod tests;
