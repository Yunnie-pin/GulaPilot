#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod action;
mod status;

use status::Status;
use std::{
    sync::{Mutex, MutexGuard, PoisonError},
    thread,
};
use tauri::{
    AppHandle, Emitter, Manager, RunEvent, WebviewUrl, WebviewWindowBuilder,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

const HOTKEY: &str = "Ctrl+Alt+K";
const TARGET: &str = "calc.exe";

struct Pilot(Mutex<Status>);

impl Pilot {
    fn status(&self) -> MutexGuard<'_, Status> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[tauri::command]
fn status(app: AppHandle) -> Status {
    app.state::<Pilot>().status().clone()
}

#[tauri::command]
fn run(app: AppHandle) {
    start(&app);
}

fn start(app: &AppHandle) {
    let app = app.clone();
    thread::spawn(move || {
        let result = action::open(TARGET);
        report(&app, |status| status.record(result));
    });
}

fn report(app: &AppHandle, change: impl FnOnce(&mut Status)) {
    let status = {
        let pilot = app.state::<Pilot>();
        let mut status = pilot.status();
        change(&mut status);
        status.clone()
    };
    let _ = app.emit("status", status);
}

fn show_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.set_focus();
        return;
    }
    let app = app.clone();
    thread::spawn(move || {
        let window = WebviewWindowBuilder::new(&app, "main", WebviewUrl::default())
            .title("GulaPilot")
            .inner_size(1000.0, 420.0)
            .min_inner_size(480.0, 360.0)
            .build();
        if let Err(error) = window {
            report(&app, |status| status.error = Some(error.to_string()));
        }
    });
}

fn add_tray(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Buka GulaPilot", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Keluar", true, None::<&str>)?;
    let mut tray = TrayIconBuilder::new()
        .tooltip("GulaPilot")
        .menu(&Menu::with_items(app, &[&open, &quit])?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => show_window(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_window(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

fn listen_to_hotkey(app: &AppHandle) {
    let result = app.global_shortcut().on_shortcut(HOTKEY, |app, _, event| {
        if event.state == ShortcutState::Pressed {
            start(app);
        }
    });
    if result.is_err() {
        report(app, |status| {
            status.error = Some(format!("{} sudah dipakai aplikasi lain", status.hotkey))
        });
        show_window(app);
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            show_window(app)
        }))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(Pilot(Mutex::new(Status {
            name: "Hitung",
            hotkey: "Ctrl + Alt + K",
            action: "Buka Kalkulator",
            runs: 0,
            error: None,
        })))
        .invoke_handler(tauri::generate_handler![status, run])
        .setup(|app| {
            add_tray(app.handle())?;
            listen_to_hotkey(app.handle());
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("GulaPilot gagal dimulai")
        .run(|_, event| {
            if let RunEvent::ExitRequested {
                api, code: None, ..
            } = event
            {
                api.prevent_exit();
            }
        });
}
