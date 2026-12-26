use crate::{
    command,
    conditions::{self, Facts},
    engine::{Stop, World},
    files, http, keyboard,
    layout::{self, Direction},
    model::{COMMAND, Step},
    open,
    params::{Params, Read},
    say,
    settings::Settings,
    store::Stored,
    system,
};
use std::{path::Path, sync::Arc, time::Duration};
use tauri::WebviewWindow;
use tauri_winrt_notification::Toast;
use windows::{
    Win32::Foundation::COLORREF,
    Win32::Graphics::Dwm::{DWMWA_CAPTION_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute},
    Win32::UI::Shell::{
        ASSOCF_NONE, ASSOCSTR_EXECUTABLE, AssocQueryStringW, QUNS_BUSY, QUNS_PRESENTATION_MODE,
        QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState,
    },
    core::{BOOL, PWSTR, w},
};

const HOUR_IN_MILLIS: i64 = 60 * 60 * 1000;

/// Carries out the actions on this computer.
pub struct Desktop {
    pub app_id: String,
    /// Names every macro can use, such as "{downloads}".
    pub places: Params,
    pub variables: Arc<Stored<Params>>,
    pub settings: Arc<Stored<Settings>>,
}

impl Desktop {
    /// Without this, Windows drops the notifications of an app that has no installer.
    pub fn register_notifications(&self) -> Result<(), String> {
        windows_registry::CURRENT_USER
            .create(format!("Software\\Classes\\AppUserModelId\\{}", self.app_id))
            .and_then(|key| key.set_string("DisplayName", "GulaPilot"))
            .map_err(|error| error.message())
    }
}

impl World for Desktop {
    fn is_paused(&self) -> bool {
        let busy = [QUNS_BUSY, QUNS_RUNNING_D3D_FULL_SCREEN, QUNS_PRESENTATION_MODE];
        self.settings.get().pause_in_full_screen
            && unsafe { SHQueryUserNotificationState() }.is_ok_and(|state| busy.contains(&state))
    }

    fn values(&self) -> Params {
        let mut values = self.places.clone();
        values.extend(self.variables.get());
        values.extend(default_browser().map(|browser| ("browser".into(), browser)));
        values
    }

    fn holds(&self, condition: &Step) -> Result<bool, String> {
        conditions::holds(condition, &Facts::now(), &self.variables.get())
    }

    fn perform(&self, kind: &str, params: &Params, stop: &Stop) -> Result<(), String> {
        match kind {
            "open" => open::open(params.text("target")?),
            "close_program" => {
                layout::close(params.text("program")?);
                Ok(())
            }
            "arrange_windows" => arrange(params, stop),
            "move_file" => files::move_into(file(params)?, Path::new(params.text("to")?)),
            "copy_file" => files::copy_into(file(params)?, Path::new(params.text("to")?)),
            "rename_file" => files::rename(file(params)?, params.text("name")?),
            "trash_file" => files::recycle(file(params)?),
            "type_text" => keyboard::type_text(params.text("text")?, stop),
            "press_keys" => keyboard::press(params.text("keys")?, stop),
            "set_clipboard" => system::set_clipboard(params.text("text")?),
            "set_volume" => system::set_volume(params.number("percent", 0..=100)?),
            "lock_screen" => system::lock_screen(),
            "sleep" => system::sleep(),
            "http_request" => {
                let save_to = params.get("save_to").filter(|name| !name.trim().is_empty());
                let name = save_to.map(|_| params.variable("save_to")).transpose()?;
                let answer = http::send(params, &http::PAUSES, stop)?;
                name.map_or(Ok(()), |name| {
                    self.variables.update(|variables| drop(variables.insert(name.into(), answer)))
                })
            }
            COMMAND => command::run(params.text("command")?, stop),
            "notify" => notify(&self.app_id, params.text("title")?, params.get("text").map_or("", String::as_str)),
            "delay" => {
                stop.wait(Duration::from_millis(params.number("millis", 0..=HOUR_IN_MILLIS)? as u64));
                Ok(())
            }
            "set_variable" => {
                let (name, value) = (params.variable("name")?, params.get("value").cloned().unwrap_or_default());
                self.variables.update(|variables| drop(variables.insert(name.into(), value)))
            }
            "increment_variable" => {
                let (name, by) = (params.variable("name")?, params.number("by", -1_000_000..=1_000_000)?);
                let current = self.variables.get().get(name).map_or(Ok(0), |value| value.trim().parse::<i64>());
                let current = current
                    .map_err(|_| say!("Isi variabel '{name}' bukan angka", "The variable '{name}' is not a number"))?;
                self.variables.update(|variables| drop(variables.insert(name.into(), (current + by).to_string())))
            }
            _ => Err(say!("Aksi ini tidak tersedia di komputer", "This action is not available on a computer")),
        }
    }
}

fn file(params: &Params) -> Result<&Path, String> {
    let file = params.text("file")?;
    if file.contains("{trigger.") {
        return Err(say!("Aksi ini butuh file dari pemicunya", "This action needs a file from its trigger"));
    }
    Ok(Path::new(file))
}

fn arrange(params: &Params, stop: &Stop) -> Result<(), String> {
    let first = params.text("left")?;
    let layout =
        if params.contains_key("layout") { params.one_of("layout", &["columns", "rows", "full"])? } else { "columns" };
    let direction = match layout {
        "full" => return layout::maximize(first, stop),
        "rows" => Direction::Rows,
        _ => Direction::Columns,
    };
    layout::arrange(first, params.text("right")?, direction, params.number("percent", 10..=90)? as i32, stop)
}

pub fn notify(app_id: &str, title: &str, text: &str) -> Result<(), String> {
    Toast::new(app_id).title(title).text1(text).show().map_err(|error| error.to_string())
}

/// Joins the title bar to the dark side bar, in both themes.
pub fn darken_title_bar(window: &WebviewWindow) {
    let Ok(window) = window.hwnd() else { return };
    let (is_dark, side_bar) = (BOOL::from(true), COLORREF(0x1b1917));
    let size = size_of::<COLORREF>() as u32;
    // Windows 10 has no colours for the title bar and keeps its own.
    unsafe {
        let _ = DwmSetWindowAttribute(window, DWMWA_USE_IMMERSIVE_DARK_MODE, (&raw const is_dark).cast(), size);
        let _ = DwmSetWindowAttribute(window, DWMWA_CAPTION_COLOR, (&raw const side_bar).cast(), size);
    }
}

pub fn default_browser() -> Option<String> {
    let mut path = [0u16; 1024];
    let mut length = path.len() as u32;
    let buffer = PWSTR(path.as_mut_ptr());
    unsafe { AssocQueryStringW(ASSOCF_NONE, ASSOCSTR_EXECUTABLE, w!("https"), w!("open"), Some(buffer), &mut length) }
        .ok()
        .ok()?;
    let path = unsafe { buffer.to_string() }.ok()?;
    Some(Path::new(&path).file_name()?.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests;
