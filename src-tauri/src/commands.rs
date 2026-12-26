//! What the window can ask for.

use crate::{
    Pilot, Results, TRAY,
    ai::{Connection, Provider},
    engine::Progress,
    history::Entry,
    lang, layout, listen, lock,
    model::{self, Macro},
    open,
    params::{Params, Read},
    say, secret,
    settings::{self, Settings},
    transfer, tray_menu, triggers,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeSet, HashMap},
    fs,
    path::{Path, PathBuf},
};
use tauri::{AppHandle, Emitter, Manager, State, Wry, async_runtime::spawn_blocking, ipc::Invoke};
use tauri_plugin_global_shortcut::GlobalShortcutExt;

const STARTUP_NAME: &str = "GulaPilot";

/// Far more than any export needs.
const EXPORT_SIZE: u64 = 10 * 1024 * 1024;

#[derive(Serialize)]
struct MacroView {
    #[serde(rename = "macro")]
    content: Macro,
    enabled: bool,
    /// When and how long the last run was; missing before the first one.
    last: Option<Entry>,
    problem: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Chat {
    OpenAi,
    Claude,
    Gemini,
}

/// Everything about the connection but its key, which never goes back to the window.
#[derive(Serialize)]
struct ConnectionView {
    provider: Provider,
    address: String,
    model: String,
    has_key: bool,
}

#[derive(Serialize)]
struct SettingsView {
    #[serde(flatten)]
    settings: Settings,
    starts_with_windows: bool,
    emergency_problem: Option<String>,
}

pub fn all() -> impl Fn(Invoke<Wry>) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        macros,
        examples,
        latest,
        save_macro,
        delete_macro,
        set_enabled,
        run,
        stop,
        history,
        clear_history,
        variables,
        set_variable,
        delete_variable,
        load_settings,
        save_settings,
        start_with_windows,
        programs,
        record_hotkey,
        is_hotkey_free,
        read_export,
        write_export,
        open_chat,
        ai_connection,
        connect_ai,
        disconnect_ai,
        ai_models,
        ask_ai,
    ]
}

#[tauri::command]
fn macros(pilot: State<Pilot>, results: State<Results>) -> Vec<MacroView> {
    let history = results.history.get();
    let problems = lock(&pilot.problems);
    let view = |content: Macro| MacroView {
        enabled: content.enabled,
        last: history.iter().find(|entry| entry.id == content.id).cloned(),
        problem: problems.get(&content.id).cloned(),
        content,
    };
    pilot.macros.get().into_iter().map(view).collect()
}

#[tauri::command]
fn examples() -> Vec<Macro> {
    model::examples()
}

/// The latest progress of each macro by its id, also of one that was only tried in the editor.
#[tauri::command]
fn latest(results: State<Results>) -> HashMap<String, Progress> {
    lock(&results.latest).clone()
}

#[tauri::command]
fn save_macro(app: AppHandle, content: Macro) -> Result<(), String> {
    app.state::<Pilot>().macros.update(|macros| match macros.iter_mut().find(|found| found.id == content.id) {
        Some(found) => *found = content,
        None => macros.push(content),
    })?;
    listen(&app);
    Ok(())
}

#[tauri::command]
fn delete_macro(app: AppHandle, id: &str) -> Result<(), String> {
    app.state::<Pilot>().macros.update(|macros| macros.retain(|found| found.id != id))?;
    listen(&app);
    Ok(())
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

/// Runs the macro as it is in the editor, saved or not.
#[tauri::command]
fn run(pilot: State<Pilot>, content: Macro) {
    pilot.engine.run_now(content);
}

#[tauri::command]
fn stop(pilot: State<Pilot>) {
    pilot.engine.stop_all();
}

#[tauri::command]
fn history(results: State<Results>) -> Vec<Entry> {
    results.history.get()
}

#[tauri::command]
fn clear_history(app: AppHandle) -> Result<(), String> {
    app.state::<Results>().history.update(Vec::clear)?;
    let _ = app.emit("changed", ());
    Ok(())
}

#[tauri::command]
fn variables(pilot: State<Pilot>) -> Params {
    pilot.variables.get()
}

#[tauri::command]
fn set_variable(app: AppHandle, name: String, value: String) -> Result<(), String> {
    let named = Params::from([("name".into(), name)]);
    let name = named.variable("name")?;
    app.state::<Pilot>().variables.update(|variables| drop(variables.insert(name.into(), value)))?;
    let _ = app.emit("changed", ());
    Ok(())
}

#[tauri::command]
fn delete_variable(app: AppHandle, name: &str) -> Result<(), String> {
    app.state::<Pilot>().variables.update(|variables| drop(variables.remove(name)))?;
    let _ = app.emit("changed", ());
    Ok(())
}

#[tauri::command]
fn load_settings(pilot: State<Pilot>) -> SettingsView {
    SettingsView {
        settings: pilot.settings.get(),
        starts_with_windows: settings::starts_with_windows(STARTUP_NAME),
        emergency_problem: lock(&pilot.problems).get(triggers::EMERGENCY).cloned(),
    }
}

#[tauri::command]
fn save_settings(app: AppHandle, changed: Settings) -> Result<(), String> {
    app.state::<Pilot>().settings.update(|settings| *settings = changed.clone())?;
    lang::set(changed.language);
    let failed = |error: tauri::Error| error.to_string();
    if let Some(tray) = app.tray_by_id(TRAY) {
        tray.set_menu(Some(tray_menu(&app).map_err(failed)?)).map_err(failed)?;
    }
    listen(&app);
    Ok(())
}

#[tauri::command]
fn start_with_windows(app: AppHandle, on: bool) -> Result<(), String> {
    settings::start_with_windows(STARTUP_NAME, on)?;
    let _ = app.emit("changed", ());
    Ok(())
}

#[tauri::command]
fn programs() -> BTreeSet<String> {
    layout::open_programs()
}

/// Shortcuts rest while a new one is recorded, so that pressing one of them starts nothing.
#[tauri::command]
fn record_hotkey(app: AppHandle, recording: bool) {
    if recording {
        let _ = app.global_shortcut().unregister_all();
    } else {
        listen(&app);
    }
}

/// Asked while recording, when none of our own shortcuts is in the way.
#[tauri::command]
fn is_hotkey_free(app: AppHandle, keys: &str) -> bool {
    let shortcuts = app.global_shortcut();
    let is_free = keys != triggers::EMERGENCY && shortcuts.register(keys).is_ok();
    let _ = shortcuts.unregister_all();
    is_free
}

/// The macros in an exported file, turned off and not saved yet.
#[tauri::command]
fn read_export(path: &Path) -> Result<Vec<Macro>, String> {
    let failed = |reason: String| say!("File tidak bisa dibaca: {}", "The file cannot be read: {}", reason);
    let size = fs::metadata(path).map_err(|error| failed(error.to_string()))?.len();
    if size > EXPORT_SIZE {
        return Err(failed(say!("ukurannya terlalu besar", "it is too large")));
    }
    transfer::read(&fs::read(path).map_err(|error| failed(error.to_string()))?)
}

/// Exports the macros with these ids, or all of them.
#[tauri::command]
fn write_export(pilot: State<Pilot>, path: &Path, ids: Option<Vec<String>>) -> Result<(), String> {
    let mut macros = pilot.macros.get();
    if let Some(ids) = ids {
        macros.retain(|found| ids.contains(&found.id));
    }
    fs::write(path, transfer::write(macros))
        .map_err(|error| say!("File tidak bisa disimpan: {}", "The file cannot be saved: {}", error))
}

/// The window can only open these sites.
#[tauri::command]
fn open_chat(chat: Chat) -> Result<(), String> {
    open::open(match chat {
        Chat::OpenAi => "https://chatgpt.com/",
        Chat::Claude => "https://claude.ai/new",
        Chat::Gemini => "https://gemini.google.com/app",
    })
}

fn connection_file(app: &AppHandle) -> Result<PathBuf, String> {
    app.path().app_data_dir().map(|folder| folder.join("ai.dat")).map_err(|error| error.to_string())
}

fn saved_connection(app: &AppHandle) -> Option<Connection> {
    serde_json::from_slice(&secret::load(&connection_file(app).ok()?)?).ok()
}

#[tauri::command]
fn ai_connection(app: AppHandle) -> Option<ConnectionView> {
    saved_connection(&app).map(|Connection { provider, address, model, key }| ConnectionView {
        provider,
        address,
        model,
        has_key: !key.is_empty(),
    })
}

#[tauri::command]
fn connect_ai(app: AppHandle, draft: Connection) -> Result<(), String> {
    let connection = draft.complete(saved_connection(&app))?;
    let content = serde_json::to_vec(&connection).map_err(|error| error.to_string())?;
    secret::save(&connection_file(&app)?, &content).map_err(|reason| {
        say!("Kunci tidak bisa disimpan dengan aman: {}", "The key cannot be stored safely: {}", reason)
    })?;
    let _ = app.emit("changed", ());
    Ok(())
}

#[tauri::command]
fn disconnect_ai(app: AppHandle) -> Result<(), String> {
    secret::forget(&connection_file(&app)?)?;
    let _ = app.emit("changed", ());
    Ok(())
}

/// Waits elsewhere, so that the window and the macros carry on.
async fn in_background<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    spawn_blocking(work).await.map_err(|error| error.to_string())?
}

#[tauri::command]
async fn ai_models(app: AppHandle, draft: Connection) -> Result<Vec<String>, String> {
    in_background(move || draft.complete(saved_connection(&app))?.models()).await
}

#[tauri::command]
async fn ask_ai(app: AppHandle, question: String) -> Result<String, String> {
    in_background(move || {
        let not_connected = || say!("Belum ada AI yang tersambung", "No AI is connected yet");
        saved_connection(&app).ok_or_else(not_connected)?.ask(&question)
    })
    .await
}
