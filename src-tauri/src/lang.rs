use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use windows::Win32::Globalization::{GetUserDefaultGeoName, GetUserDefaultUILanguage};

const INDONESIAN: u16 = 0x21;
const PRIMARY_LANGUAGE: u16 = 0x3ff;

static ENGLISH: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    Id,
    En,
}

impl Default for Language {
    /// Indonesian when Windows is in Indonesian or set to Indonesia.
    fn default() -> Self {
        let mut region = [0u16; 16];
        let length = unsafe { GetUserDefaultGeoName(&mut region) }.max(1) as usize;
        let is_indonesia = String::from_utf16_lossy(&region[..length - 1]) == "ID";
        let speaks_indonesian = unsafe { GetUserDefaultUILanguage() } & PRIMARY_LANGUAGE == INDONESIAN;
        if is_indonesia || speaks_indonesian { Self::Id } else { Self::En }
    }
}

pub fn set(language: Language) {
    ENGLISH.store(language == Language::En, Ordering::Relaxed);
}

pub fn current() -> Language {
    if ENGLISH.load(Ordering::Relaxed) { Language::En } else { Language::Id }
}

pub fn pick<T>(language: Language, indonesian: impl FnOnce() -> T, english: impl FnOnce() -> T) -> T {
    match language {
        Language::Id => indonesian(),
        Language::En => english(),
    }
}

/// A text in the language of the app: first Indonesian, then English.
#[macro_export]
macro_rules! say {
    ($id:literal, $en:literal $(, $value:expr)* $(,)?) => {
        $crate::lang::pick($crate::lang::current(), || format!($id $(, $value)*), || format!($en $(, $value)*))
    };
}

#[cfg(test)]
mod tests;
