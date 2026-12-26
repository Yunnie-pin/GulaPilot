#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ai;
mod battery;
mod clock;
mod command;
mod commands;
mod conditions;
mod desktop;
mod drives;
mod engine;
mod files;
mod history;
mod http;
mod keyboard;
mod lang;
mod layout;
mod model;
mod open;
mod params;
mod secret;
mod settings;
mod store;
mod system;
mod transfer;
mod triggers;

use desktop::Desktop;
use engine::{Engine, Progress, Report};
use history::Entry;
use model::{Macro, Step};
use params::Params;
use settings::Settings;
use std::{
    collections::HashMap,
    env,
    path::PathBuf,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    thread,
};
use store::Stored;
use tauri::{
    App, AppHandle, Emitter, Manager, RunEvent, WebviewUrl, WebviewWindowBuilder, WindowEvent,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};
use triggers::Triggers;

const TRAY: &str = "main";

struct Pilot {
    macros: Arc<Stored<Vec<Macro>>>,
    variables: Arc<Stored<Params>>,
    settings: Arc<Stored<Settings>>,
    engine: Arc<Engine<Desktop>>,
    places: Params,
    triggers: Mutex<Triggers>,
    /// Why a macro cannot be listened to, by its id.
    problems: Mutex<HashMap<String, String>>,
}

struct Results {
    /// The latest result of each macro, by its id.
    latest: Mutex<HashMap<String, Progress>>,
    history: Stored<Vec<Entry>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn listen(app: &AppHandle) {
    let pilot = app.state::<Pilot>();
    let problems = lock(&pilot.triggers).listen(app, &pilot.engine, &pilot.macros.get(), &pilot.places);
    *lock(&pilot.problems) = problems.into_iter().collect();
    let _ = app.emit("changed", ());
}

fn record(app: &AppHandle, settings: &Stored<Settings>, report: Report) {
    let results = app.state::<Results>();
    if report.progress != Progress::Running {
        let _ = results.history.update(|entries| history::add(entries, Entry::new(&report)));
    }
    // The run that is still busy says more than the attempt that was skipped.
    if report.progress != Progress::Busy {
        let earlier = lock(&results.latest).insert(report.found.id.clone(), report.progress.clone());
        // One notification for a macro that keeps failing on every file.
        let failed_before = matches!(earlier, Some(Progress::Failed { .. }));
        if let Progress::Failed { reason, .. } = &report.progress
            && !failed_before
            && settings.get().notify_failures
        {
            let title = say!("{} gagal", "{} failed", report.found.name);
            let _ = desktop::notify(&app.config().identifier, &title, reason);
        }
    }
    let _ = app.emit("changed", ());
}

fn set_up(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    let app = app.handle();
    let folder = app.path().app_data_dir()?;
    let place = |path: PathBuf| path.to_string_lossy().into_owned();
    let mut places = Params::from([
        ("downloads".into(), place(app.path().download_dir()?)),
        ("documents".into(), place(app.path().document_dir()?)),
    ]);
    places.extend(desktop::default_browser().map(|browser| ("browser".into(), browser)));
    let settings = Arc::new(Stored::open(folder.join("settings.json"), Settings::default)?);
    lang::set(settings.get().language);
    let macros = Arc::new(Stored::open(folder.join("macros.json"), Vec::new)?);
    let variables = Arc::new(Stored::open(folder.join("variables.json"), Params::new)?);
    let history = Stored::open(folder.join("history.json"), Vec::new)?;

    let desktop = Desktop {
        app_id: app.config().identifier.clone(),
        places: places.clone(),
        variables: Arc::clone(&variables),
        settings: Arc::clone(&settings),
    };
    desktop.register_notifications()?;
    app.manage(Results { latest: Mutex::default(), history });
    let (stored, handle, shared) = (Arc::clone(&macros), app.clone(), Arc::clone(&settings));
    let engine = Engine::new(desktop, move || stored.get(), move |report| record(&handle, &shared, report));
    let (triggers, problems) = Default::default();
    app.manage(Pilot { macros, variables, settings, engine, places, triggers, problems });

    add_tray(app)?;
    listen(app);
    if env::args().any(|argument| argument == settings::IN_TRAY) {
        app.state::<Pilot>().engine.fire(&Step::new("boot", &[]), Params::new());
    } else {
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
            .inner_size(1200.0, 780.0)
            .min_inner_size(1000.0, 600.0)
            .center()
            .build()
            .map(|window| desktop::darken_title_bar(&window))
    });
}

fn tray_menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let item = |id: &str, text: String| MenuItem::with_id(app, id, text, true, None::<&str>);
    Menu::with_items(
        app,
        &[
            &item("open", say!("Buka GulaPilot", "Open GulaPilot"))?,
            &item("stop", say!("Hentikan yang berjalan", "Stop what is running"))?,
            &item("quit", say!("Keluar", "Quit"))?,
        ],
    )
}

fn add_tray(app: &AppHandle) -> tauri::Result<()> {
    let mut tray = TrayIconBuilder::with_id(TRAY)
        .tooltip("GulaPilot")
        .menu(&tray_menu(app)?)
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
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(commands::all())
        .setup(set_up)
        .build(tauri::generate_context!())
        .expect("GulaPilot gagal dimulai")
        .run(|app, event| {
            match event {
                RunEvent::ExitRequested { api, code: None, .. } => api.prevent_exit(),
                // The window may have closed while it recorded a shortcut, with all of them at rest.
                RunEvent::WindowEvent { event: WindowEvent::Destroyed, .. } => listen(app),
                _ => {}
            }
        });
}
