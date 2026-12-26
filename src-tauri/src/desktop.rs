use crate::{
    conditions::{self, Facts},
    engine::{Stop, World},
    files, layout,
    model::Step,
    open,
    params::{Params, Read},
    store::Stored,
};
use std::{path::Path, sync::Arc, time::Duration};
use tauri_winrt_notification::Toast;
use windows::{
    Win32::UI::Shell::{ASSOCF_NONE, ASSOCSTR_EXECUTABLE, AssocQueryStringW},
    core::{PWSTR, w},
};

const HOUR_IN_MILLIS: i64 = 60 * 60 * 1000;

/// Carries out the actions on this computer.
pub struct Desktop {
    pub app_id: String,
    /// Names every macro can use, such as "{downloads}".
    pub places: Params,
    pub variables: Arc<Stored<Params>>,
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
            "move_file" => {
                let file = params.text("file")?;
                if file.contains("{trigger.") {
                    return Err("Aksi ini butuh file dari pemicunya".into());
                }
                files::move_into(Path::new(file), Path::new(params.text("to")?))
            }
            "arrange_windows" => {
                let percent = params.number("percent", 10..=90)? as i32;
                layout::arrange(params.text("left")?, params.text("right")?, percent, stop)
            }
            "notify" => Toast::new(&self.app_id)
                .title(params.text("title")?)
                .text1(params.get("text").map_or("", String::as_str))
                .show()
                .map_err(|error| error.to_string()),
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
                let current = current.map_err(|_| format!("Isi variabel '{name}' bukan angka"))?;
                self.variables.update(|variables| drop(variables.insert(name.into(), (current + by).to_string())))
            }
            _ => Err("Aksi ini tidak tersedia di komputer".into()),
        }
    }
}

fn default_browser() -> Option<String> {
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
