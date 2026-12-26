use crate::{
    model::{Action, COMMAND, IF, Macro, Step},
    params::{Params, substitute, substitute_command},
    say,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, VecDeque},
    sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError},
    thread,
    time::{Duration, Instant},
};

const RUNS_PER_MINUTE: usize = 100;
const MINUTE: Duration = Duration::from_secs(60);

/// Events that wait for their turn while the macro runs; others are skipped.
const QUEUED: [&str; 2] = ["file_added", "drive"];

/// What the engine needs from the computer.
pub trait World: Send + Sync + 'static {
    /// While paused, triggers start nothing.
    fn is_paused(&self) -> bool {
        false
    }
    fn values(&self) -> Params;
    fn holds(&self, condition: &Step) -> Result<bool, String>;
    fn perform(&self, kind: &str, params: &Params, stop: &Stop) -> Result<(), String>;
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Progress {
    Running,
    Completed,
    Skipped { condition: String },
    Busy,
    Stopped,
    Failed { action: String, reason: String },
}

/// A step in the run of a macro, told as it happens.
pub struct Report<'a> {
    pub found: &'a Macro,
    /// Missing for a test run.
    pub trigger: Option<&'a Step>,
    pub values: &'a Params,
    pub progress: Progress,
    pub time: Duration,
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

    pub fn set(&self) {
        *lock(&self.0.0) = true;
        self.0.1.notify_all();
    }
}

#[derive(Default)]
struct Event {
    /// Missing for a test run.
    trigger: Option<Step>,
    values: Params,
}

#[derive(Default)]
struct Run {
    waiting: VecDeque<Event>,
    stop: Stop,
}

enum Turn {
    Now(Event, Stop),
    Later,
    Skipped(Event),
}

type Macros = dyn Fn() -> Vec<Macro> + Send + Sync;
type Listener = dyn Fn(Report) + Send + Sync;

pub struct Engine<W> {
    world: W,
    macros: Box<Macros>,
    listener: Box<Listener>,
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
        listener: impl Fn(Report) + Send + Sync + 'static,
    ) -> Arc<Self> {
        Arc::new(Self {
            world,
            macros: Box::new(macros),
            listener: Box::new(listener),
            running: Mutex::default(),
            starts: Mutex::default(),
        })
    }

    /// `data` describes the event, for example "path" for a new file.
    pub fn fire(self: &Arc<Self>, trigger: &Step, data: Params) {
        let values: Params = data.into_iter().map(|(key, value)| (format!("trigger.{key}"), value)).collect();
        for found in (self.macros)().into_iter().filter(|found| starts_on(found, trigger)) {
            let event = Event { trigger: Some(trigger.clone()), values: values.clone() };
            match self.obstacle(&found, &values) {
                Some(condition) => self.tell(&found, &event, Progress::Skipped { condition }, Duration::ZERO),
                None => self.start(found, event),
            }
        }
    }

    /// A test run: the switch and the conditions are ignored.
    pub fn run_now(self: &Arc<Self>, found: Macro) {
        self.start(found, Event::default());
    }

    /// Why the macro may not start. A condition that cannot be checked counts as not met, so it never runs by guessing.
    fn obstacle(&self, found: &Macro, values: &Params) -> Option<String> {
        if self.world.is_paused() {
            return Some("paused".into());
        }
        let unmet = found.constraints.iter().find(|condition| !self.holds(condition, values).unwrap_or(false));
        unmet.map(|condition| condition.kind.clone())
    }

    fn tell(&self, found: &Macro, event: &Event, progress: Progress, time: Duration) {
        (self.listener)(Report { found, trigger: event.trigger.as_ref(), values: &event.values, progress, time });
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

    fn start(self: &Arc<Self>, found: Macro, event: Event) {
        let (event, stop) = match self.take_turn(&found.id, event) {
            Turn::Now(event, stop) => (event, stop),
            Turn::Later => return,
            Turn::Skipped(event) => return self.tell(&found, &event, Progress::Busy, Duration::ZERO),
        };
        self.tell(&found, &event, Progress::Running, Duration::ZERO);
        let engine = Arc::clone(self);
        thread::spawn(move || {
            let mut current = Some((found, event));
            while let Some((found, event)) = current {
                let start = Instant::now();
                let result = engine.run(&found, &event.values, &stop);
                engine.tell(&found, &event, result, start.elapsed());
                let Some(event) = engine.next_event(&found.id) else { break };
                // The user may have changed or turned off the macro while the event waited.
                let changed = engine.find(&found.id);
                let changed =
                    changed.filter(|found| event.trigger.as_ref().is_some_and(|trigger| starts_on(found, trigger)));
                if changed.is_none() {
                    lock(&engine.running).remove(&found.id);
                }
                current = changed.map(|found| (found, event));
                if let Some((found, event)) = &current {
                    engine.tell(found, event, Progress::Running, Duration::ZERO);
                }
            }
        });
    }

    fn take_turn(&self, id: &str, event: Event) -> Turn {
        let mut running = lock(&self.running);
        let is_queued = event.trigger.as_ref().is_some_and(|trigger| QUEUED.contains(&trigger.kind.as_str()));
        match running.get_mut(id) {
            None => {
                let run = Run::default();
                let stop = run.stop.clone();
                running.insert(id.into(), run);
                Turn::Now(event, stop)
            }
            Some(run) if is_queued => {
                run.waiting.push_back(event);
                Turn::Later
            }
            Some(_) => Turn::Skipped(event),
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
            let reason = say!(
                "Berjalan lebih dari {} kali dalam satu menit, jadi ditahan dulu",
                "Ran more than {} times in a minute, so it is held back",
                RUNS_PER_MINUTE
            );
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
                let condition =
                    action.condition.as_ref().ok_or_else(|| say!("Syaratnya belum dipilih", "No condition was chosen"));
                let met = condition.and_then(|condition| self.holds(condition, values));
                let met = met.map_err(|reason| (IF.to_string(), reason))?;
                self.run_actions(if met { &action.then } else { &action.otherwise }, values, stop)?;
            } else {
                let values = self.all_values(values);
                let params = match action.kind.as_str() {
                    COMMAND => substitute_command(&action.params, &values),
                    _ => Ok(substitute(&action.params, &values)),
                };
                let done = params.and_then(|params| self.world.perform(&action.kind, &params, stop));
                done.map_err(|reason| (action.kind.clone(), reason))?;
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
