use crate::lang::Language;
use serde::{Deserialize, Serialize};
use std::env;

/// Started this way, the app stays in the tray.
pub const IN_TRAY: &str = "--tray";

const STARTUP: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub language: Language,
    pub theme: Theme,
    pub pause_in_full_screen: bool,
    pub notify_failures: bool,
}

impl Default for Settings {
    fn default() -> Self {
        let (language, theme) = Default::default();
        Self { language, theme, pause_in_full_screen: true, notify_failures: true }
    }
}

fn startup_command() -> Result<String, String> {
    let program = env::current_exe().map_err(|error| error.to_string())?;
    Ok(format!("\"{}\" {IN_TRAY}", program.display()))
}

/// Whether this copy of the app starts, not one in another folder.
pub fn starts_with_windows(name: &str) -> bool {
    let found = windows_registry::CURRENT_USER.open(STARTUP).and_then(|key| key.get_string(name));
    startup_command().is_ok_and(|command| found.is_ok_and(|found| found == command))
}

pub fn start_with_windows(name: &str, on: bool) -> Result<(), String> {
    if !on && !starts_with_windows(name) {
        return Ok(());
    }
    let command = startup_command()?;
    windows_registry::CURRENT_USER
        .create(STARTUP)
        .and_then(|key| match on {
            true => key.set_string(name, command),
            false => key.remove_value(name),
        })
        .map_err(|error| error.message())
}

#[cfg(test)]
mod tests;
