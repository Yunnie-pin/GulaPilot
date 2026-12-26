use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};

static INDONESIAN: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    Id,
    #[default]
    En,
}

pub fn set(language: Language) {
    INDONESIAN.store(language == Language::Id, Ordering::Relaxed);
}

pub fn current() -> Language {
    if INDONESIAN.load(Ordering::Relaxed) { Language::Id } else { Language::En }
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
