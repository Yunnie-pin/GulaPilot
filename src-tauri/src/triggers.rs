use crate::{
    battery::{self, Crossing},
    engine::{Engine, World},
    files,
    model::{Macro, Step},
    params::{Params, Read, substitute},
};
use notify::{
    Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher,
    event::{ModifyKind, RenameMode},
};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, PoisonError,
        mpsc::{RecvTimeoutError, Sender, channel},
    },
    thread,
    time::Duration,
};
use tauri::{AppHandle, Runtime};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

const BATTERY_PAUSE: Duration = Duration::from_secs(30);
const FILE_PAUSE: Duration = Duration::from_millis(500);
const FILE_ATTEMPTS: u32 = 1200;

/// Listens for the triggers of the macros that are on. Dropping a field stops what it listens to.
#[derive(Default)]
pub struct Triggers {
    watchers: Vec<RecommendedWatcher>,
    battery: Option<Sender<()>>,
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
        *self = Self::default();
        let _ = app.global_shortcut().unregister_all();

        let mut problems = Vec::new();
        let mut crossings = Vec::new();
        let mut heard: Vec<(&Step, Result<(), String>)> = Vec::new();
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
                        "battery_level" => {
                            Crossing::new(&params).map(|crossing| crossings.push((trigger.clone(), crossing)))
                        }
                        kind => Err(format!("Pemicu '{kind}' tidak tersedia di komputer")),
                    };
                    heard.push((trigger, result.clone()));
                    result
                }
            };
            if let Err(reason) = result {
                problems.push((found.id.clone(), reason));
            }
        }
        if !crossings.is_empty() {
            self.battery = Some(follow_battery(engine, crossings, || battery::read().0, BATTERY_PAUSE));
        }
        problems
    }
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
    listening.map_err(|_| format!("Pintasan {keys} tidak bisa dipakai, mungkin sudah dipakai aplikasi lain"))
}

fn follow_battery<W: World>(
    engine: &Arc<Engine<W>>,
    mut crossings: Vec<(Step, Crossing)>,
    read: impl Fn() -> Option<i64> + Send + 'static,
    pause: Duration,
) -> Sender<()> {
    let engine = Arc::clone(engine);
    let (stop, stopped) = channel();
    thread::spawn(move || {
        loop {
            if let Some(level) = read() {
                for (trigger, crossing) in &mut crossings {
                    if crossing.update(level) {
                        engine.fire(trigger, Params::from([("percent".into(), level.to_string())]));
                    }
                }
            }
            if stopped.recv_timeout(pause) != Err(RecvTimeoutError::Timeout) {
                break;
            }
        }
    });
    stop
}

fn watch<W: World>(engine: &Arc<Engine<W>>, trigger: &Step, params: &Params) -> Result<RecommendedWatcher, String> {
    let folder = PathBuf::from(params.text("folder")?);
    let patterns = params.get("pattern").cloned().unwrap_or_default();
    let failed = |error: notify::Error| format!("Folder {} tidak bisa dipantau: {error}", folder.display());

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
            if !files::matches(&patterns, &name) || !is_new() {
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
