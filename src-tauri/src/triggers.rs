use crate::{
    battery::{self, Threshold},
    clock::{self, Schedule},
    drives,
    engine::{Engine, World},
    files, layout,
    model::{Macro, Step},
    params::{Params, Read, substitute},
    say,
};
use notify::{
    Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher,
    event::{ModifyKind, RenameMode},
};
use std::{
    collections::{BTreeSet, HashSet},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicU64, Ordering},
        mpsc::{RecvTimeoutError, Sender, channel},
    },
    thread,
    time::Duration,
};
use tauri::{AppHandle, Runtime};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

const BATTERY_PAUSE: Duration = Duration::from_secs(30);
const CHANGE_PAUSE: Duration = Duration::from_secs(2);
const CLOCK_PAUSE: Duration = Duration::from_secs(5);
const FILE_PAUSE: Duration = Duration::from_millis(500);
const FILE_ATTEMPTS: u32 = 1200;

pub const EMERGENCY: &str = "Ctrl+Alt+Escape";

/// Listens for the triggers of the macros that are on. Dropping a field stops what it listens to.
#[derive(Default)]
pub struct Triggers {
    watchers: Vec<RecommendedWatcher>,
    followers: Vec<Sender<()>>,
    /// The last minute that was looked at, so that listening anew never skips one. It is 0 while no macro needs it.
    minute: Arc<AtomicU64>,
}

/// The macros that wait for something that has to be looked at again and again.
#[derive(Default)]
struct Followed {
    levels: Vec<(Step, Threshold)>,
    chargers: Vec<(Step, bool)>,
    schedules: Vec<(Step, Schedule)>,
    programs: Vec<(Step, String, bool)>,
    drives: Vec<(Step, bool)>,
}

impl Triggers {
    /// Listens to these macros instead of the previous ones. Returns why a macro cannot be listened to, by its id.
    pub fn listen<R: Runtime, W: World>(
        &mut self,
        app: &AppHandle<R>,
        engine: &Arc<Engine<W>>,
        macros: &[Macro],
        values: &Params,
    ) -> Vec<(String, String)> {
        self.watchers.clear();
        self.followers.clear();
        let _ = app.global_shortcut().unregister_all();

        let mut problems = Vec::new();
        let mut followed = Followed::default();
        let mut heard: Vec<(&Step, Result<(), String>)> = Vec::new();
        if let Err(reason) = listen_for_emergency(app, engine) {
            problems.push((EMERGENCY.into(), reason));
        }
        for (found, trigger) in
            macros.iter().filter(|found| found.enabled).flat_map(|m| m.triggers.iter().map(move |t| (m, t)))
        {
            let result = match heard.iter().find(|(known, _)| *known == trigger) {
                Some((_, result)) => result.clone(),
                None => {
                    let params = substitute(&trigger.params, values);
                    let result = match trigger.kind.as_str() {
                        "hotkey" => listen_to_hotkey(app, engine, trigger, &params),
                        "file_added" => watch(engine, trigger, &params).map(|watcher| self.watchers.push(watcher)),
                        // Fired once by the app itself when it starts.
                        "boot" => Ok(()),
                        _ => followed.add(trigger, &params),
                    };
                    heard.push((trigger, result.clone()));
                    result
                }
            };
            if let Err(reason) = result {
                problems.push((found.id.clone(), reason));
            }
        }
        self.follow(engine, followed);
        problems
    }

    fn follow<W: World>(&mut self, engine: &Arc<Engine<W>>, followed: Followed) {
        let Followed { levels, chargers, schedules, programs, drives } = followed;
        if !levels.is_empty() {
            let events = move |before: &i64, after: &i64| level_events(&levels, *before, *after);
            self.followers.push(follow(engine, BATTERY_PAUSE, None, || battery::read().0, events));
        }
        if !chargers.is_empty() {
            let events = move |before: &bool, after: &bool| charger_events(&chargers, *before, *after);
            self.followers.push(follow(engine, CHANGE_PAUSE, None, || Some(battery::read().1), events));
        }
        if !programs.is_empty() {
            let events = move |before: &_, after: &_| program_events(&programs, before, after);
            self.followers.push(follow(engine, CHANGE_PAUSE, None, || Some(layout::open_programs()), events));
        }
        if !drives.is_empty() {
            let events = move |before: &u32, after: &u32| drive_events(&drives, *before, *after);
            self.followers.push(follow(engine, CHANGE_PAUSE, None, || Some(drives::read()), events));
        }
        if schedules.is_empty() {
            self.minute.store(0, Ordering::Relaxed);
        } else {
            let last = Some(self.minute.load(Ordering::Relaxed)).filter(|minute| *minute != 0);
            let minute = Arc::clone(&self.minute);
            let read = move || {
                let now = clock::now();
                minute.store(now, Ordering::Relaxed);
                Some(now)
            };
            let events = move |before: &u64, now: &u64| {
                let due = schedules.iter().filter(|(_, schedule)| schedule.is_due(*before, *now));
                due.map(|(trigger, _)| (trigger.clone(), Params::new())).collect()
            };
            self.followers.push(follow(engine, CLOCK_PAUSE, last, read, events));
        }
    }
}

impl Followed {
    fn add(&mut self, trigger: &Step, params: &Params) -> Result<(), String> {
        let trigger = trigger.clone();
        let is_connected = || Ok::<_, String>(params.one_of("state", &["connected", "disconnected"])? == "connected");
        match trigger.kind.as_str() {
            "battery_level" => self.levels.push((trigger, Threshold::new(params)?)),
            "charging" => self.chargers.push((trigger, is_connected()?)),
            "drive" => self.drives.push((trigger, is_connected()?)),
            "time" => self.schedules.push((trigger, Schedule::new(params)?)),
            "program" => {
                let is_opened = params.one_of("state", &["opened", "closed"])? == "opened";
                self.programs.push((trigger, params.text("program")?.to_lowercase(), is_opened));
            }
            kind => {
                return Err(say!(
                    "Pemicu '{kind}' tidak tersedia di komputer",
                    "The trigger '{kind}' is not available on a computer"
                ));
            }
        }
        Ok(())
    }
}

/// The triggers to fire, each with what happened.
type Events = Vec<(Step, Params)>;

fn level_events(levels: &[(Step, Threshold)], before: i64, after: i64) -> Events {
    let crossed = levels.iter().filter(|(_, threshold)| threshold.is_crossed(before, after));
    crossed.map(|(trigger, _)| (trigger.clone(), Params::from([("percent".into(), after.to_string())]))).collect()
}

fn charger_events(chargers: &[(Step, bool)], before: bool, after: bool) -> Events {
    let changed = chargers.iter().filter(|(_, connected)| before != after && *connected == after);
    changed.map(|(trigger, _)| (trigger.clone(), Params::new())).collect()
}

fn program_events(wanted: &[(Step, String, bool)], before: &BTreeSet<String>, after: &BTreeSet<String>) -> Events {
    let find = |programs: &BTreeSet<String>, name: &str| programs.iter().find(|p| p.to_lowercase() == name).cloned();
    let changed = wanted.iter().filter_map(|(trigger, name, is_opened)| {
        let program = match (find(before, name), find(after, name)) {
            (None, Some(program)) if *is_opened => program,
            (Some(program), None) if !*is_opened => program,
            _ => return None,
        };
        Some((trigger.clone(), Params::from([("name".into(), program)])))
    });
    changed.collect()
}

fn drive_events(wanted: &[(Step, bool)], before: u32, after: u32) -> Events {
    let (added, removed) = drives::changes(before, after);
    let of = |(trigger, connected): &(Step, bool)| {
        let letters = if *connected { &added } else { &removed };
        let event = |letter: &char| {
            let data = [("path".into(), drives::root(*letter)), ("name".into(), drives::name(*letter))];
            (trigger.clone(), Params::from(data))
        };
        letters.iter().map(event).collect::<Vec<_>>()
    };
    wanted.iter().flat_map(of).collect()
}

/// Reads something again after each pause and fires what follows from the change. The first reading is only a baseline.
fn follow<W: World, T: Send + 'static>(
    engine: &Arc<Engine<W>>,
    pause: Duration,
    mut before: Option<T>,
    read: impl Fn() -> Option<T> + Send + 'static,
    events: impl Fn(&T, &T) -> Events + Send + 'static,
) -> Sender<()> {
    let engine = Arc::clone(engine);
    let (stop, stopped) = channel();
    thread::spawn(move || {
        loop {
            if let Some(after) = read() {
                for (trigger, data) in before.iter().flat_map(|before| events(before, &after)) {
                    engine.fire(&trigger, data);
                }
                before = Some(after);
            }
            if stopped.recv_timeout(pause) != Err(RecvTimeoutError::Timeout) {
                break;
            }
        }
    });
    stop
}

/// Stops every macro, even one that has taken over the keyboard.
fn listen_for_emergency<R: Runtime, W: World>(app: &AppHandle<R>, engine: &Arc<Engine<W>>) -> Result<(), String> {
    let engine = Arc::clone(engine);
    let listening = app.global_shortcut().on_shortcut(EMERGENCY, move |_, _, event| {
        if event.state == ShortcutState::Pressed {
            engine.stop_all();
        }
    });
    listening.map_err(|_| taken(EMERGENCY))
}

fn listen_to_hotkey<R: Runtime, W: World>(
    app: &AppHandle<R>,
    engine: &Arc<Engine<W>>,
    trigger: &Step,
    params: &Params,
) -> Result<(), String> {
    let keys = params.text("keys")?;
    let (engine, trigger) = (Arc::clone(engine), trigger.clone());
    let listening = app.global_shortcut().on_shortcut(keys, move |_, _, event| {
        if event.state == ShortcutState::Pressed {
            engine.fire(&trigger, Params::new());
        }
    });
    listening.map_err(|_| taken(keys))
}

fn taken(keys: &str) -> String {
    say!(
        "Pintasan {keys} tidak bisa dipakai, mungkin sudah dipakai aplikasi lain",
        "The shortcut {keys} cannot be used, another app may already use it"
    )
}

fn watch<W: World>(engine: &Arc<Engine<W>>, trigger: &Step, params: &Params) -> Result<RecommendedWatcher, String> {
    let folder = PathBuf::from(params.text("folder")?);
    let patterns = params.get("pattern").cloned().unwrap_or_default();
    let failed = |error: notify::Error| {
        say!("Folder {} tidak bisa dipantau: {}", "The folder {} cannot be watched: {}", folder.display(), error)
    };

    let (engine, trigger) = (Arc::clone(engine), trigger.clone());
    let waiting = Arc::new(Mutex::new(HashSet::new()));
    let mut watcher = notify::recommended_watcher(move |event: notify::Result<Event>| {
        let Ok(event) = event else { return };
        if !matches!(event.kind, EventKind::Create(_) | EventKind::Modify(ModifyKind::Name(RenameMode::To))) {
            return;
        }
        for path in event.paths {
            let Some(name) = path.file_name().map(|name| name.to_string_lossy().into_owned()) else { continue };
            // A browser may create the file empty, then replace it: both belong to the same download.
            let is_new = || waiting.lock().unwrap_or_else(PoisonError::into_inner).insert(path.clone());
            if !files::matches(&patterns, &name) || files::is_ours(&path) || !is_new() {
                continue;
            }
            let (engine, trigger, waiting) = (Arc::clone(&engine), trigger.clone(), Arc::clone(&waiting));
            thread::spawn(move || {
                let ready = wait_until_ready(&path);
                waiting.lock().unwrap_or_else(PoisonError::into_inner).remove(&path);
                if ready {
                    let path = path.to_string_lossy().into_owned();
                    engine.fire(&trigger, Params::from([("path".into(), path), ("name".into(), name)]));
                }
            });
        }
    })
    .map_err(failed)?;
    watcher.watch(&folder, RecursiveMode::NonRecursive).map_err(failed)?;
    Ok(watcher)
}

fn wait_until_ready(file: &Path) -> bool {
    for _ in 0..FILE_ATTEMPTS {
        if files::is_ready(file) {
            return true;
        }
        if !file.is_file() {
            return false;
        }
        thread::sleep(FILE_PAUSE);
    }
    false
}

#[cfg(test)]
mod tests;
