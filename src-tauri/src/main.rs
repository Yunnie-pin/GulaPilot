#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod battery;
mod conditions;
mod desktop;
mod engine;
mod files;
mod layout;
mod model;
mod open;
mod params;
mod store;
mod triggers;

use desktop::Desktop;
use engine::{Engine, Progress};
use model::Macro;
use params::Params;
use serde::Serialize;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    thread,
};
use store::Stored;
use tauri::{
    App, AppHandle, Emitter, Manager, RunEvent, WebviewUrl, WebviewWindowBuilder,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};
use triggers::Triggers;

struct Pilot {
    macros: Arc<Stored<Vec<Macro>>>,
    engine: Arc<Engine<Desktop>>,
    places: Params,
    triggers: Mutex<Triggers>,
    problems: Mutex<HashMap<String, String>>,
}

/// The latest result of each macro, by its id.
#[derive(Default)]
struct Results(Mutex<HashMap<String, Progress>>);

#[derive(Serialize)]
struct MacroView {
    #[serde(rename = "macro")]
    content: Macro,
    enabled: bool,
    result: Option<Progress>,
    problem: Option<String>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[tauri::command]
fn macros(app: AppHandle) -> Vec<MacroView> {
    let pilot = app.state::<Pilot>();
    let results = app.state::<Results>();
    let (results, problems) = (lock(&results.0), lock(&pilot.problems));
    let view = |content: Macro| MacroView {
        enabled: content.enabled,
        result: results.get(&content.id).cloned(),
        problem: problems.get(&content.id).cloned(),
        content,
    };
    pilot.macros.get().into_iter().map(view).collect()
}

#[tauri::command]
fn set_enabled(app: AppHandle, id: &str, enabled: bool) -> Result<(), String> {
    app.state::<Pilot>().macros.update(|macros| {
        for found in macros.iter_mut().filter(|found| found.id == id) {
            found.enabled = enabled;
        }
    })?;
    listen(&app);
    Ok(())
}

#[tauri::command]
fn run(app: AppHandle, id: &str) {
    app.state::<Pilot>().engine.run_now(id);
}

#[tauri::command]
fn stop(app: AppHandle) {
    app.state::<Pilot>().engine.stop_all();
}

fn listen(app: &AppHandle) {
    let pilot = app.state::<Pilot>();
    let problems = lock(&pilot.triggers).listen(app, &pilot.engine, &pilot.macros.get(), &pilot.places);
    *lock(&pilot.problems) = problems.into_iter().collect();
    let _ = app.emit("changed", ());
}

fn record(app: &AppHandle, id: &str, progress: Progress) {
    // The run that is still busy says more than the attempt that was skipped.
    if progress != Progress::Busy {
        lock(&app.state::<Results>().0).insert(id.into(), progress);
        let _ = app.emit("changed", ());
    }
}

fn set_up(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    let app = app.handle();
    let folder = app.path().app_data_dir()?;
    let place = |path: std::path::PathBuf| path.to_string_lossy().into_owned();
    let places = Params::from([
        ("downloads".into(), place(app.path().download_dir()?)),
        ("documents".into(), place(app.path().document_dir()?)),
    ]);
    let macros = Arc::new(Stored::open(folder.join("macros.json"), model::examples)?);
    let desktop = Desktop {
        app_id: app.config().identifier.clone(),
        places: places.clone(),
        variables: Arc::new(Stored::open(folder.join("variables.json"), Params::new)?),
    };
    desktop.register_notifications()?;

    let (stored, handle) = (Arc::clone(&macros), app.clone());
    let engine = Engine::new(desktop, move || stored.get(), move |id, progress| record(&handle, id, progress));
    app.manage(Results::default());
    app.manage(Pilot { macros, engine, places, triggers: Mutex::default(), problems: Mutex::default() });
    add_tray(app)?;
    listen(app);
    if !lock(&app.state::<Pilot>().problems).is_empty() {
        show_window(app);
    }
    Ok(())
}

fn show_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.set_focus();
        return;
    }
    let app = app.clone();
    // Building a window on the main thread can lock up on Windows.
    thread::spawn(move || {
        WebviewWindowBuilder::new(&app, "main", WebviewUrl::default())
            .title("GulaPilot")
            .inner_size(1000.0, 480.0)
            .min_inner_size(480.0, 360.0)
            .build()
    });
}

fn add_tray(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Buka GulaPilot", true, None::<&str>)?;
    let stop = MenuItem::with_id(app, "stop", "Hentikan yang berjalan", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Keluar", true, None::<&str>)?;
    let mut tray = TrayIconBuilder::new()
        .tooltip("GulaPilot")
        .menu(&Menu::with_items(app, &[&open, &stop, &quit])?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => show_window(app),
            "stop" => app.state::<Pilot>().engine.stop_all(),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                show_window(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| show_window(app)))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .invoke_handler(tauri::generate_handler![macros, set_enabled, run, stop])
        .setup(set_up)
        .build(tauri::generate_context!())
        .expect("GulaPilot gagal dimulai")
        .run(|_, event| {
            if let RunEvent::ExitRequested { api, code: None, .. } = event {
                api.prevent_exit();
            }
        });
}
