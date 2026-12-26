use crate::say;
use serde::{Serialize, de::DeserializeOwned};
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
};

/// A value kept in a JSON file.
pub struct Stored<T> {
    path: PathBuf,
    value: Mutex<T>,
}

impl<T: Clone + Default + Serialize + DeserializeOwned> Stored<T> {
    /// `initial` is used and saved when there is no file yet. A corrupt file is kept aside, so nothing is lost.
    pub fn open(path: PathBuf, initial: impl FnOnce() -> T) -> Result<Self, String> {
        let value = match fs::read(&path) {
            Ok(bytes) => match serde_json::from_slice(&bytes) {
                Ok(value) => value,
                Err(_) => {
                    fs::rename(&path, path.with_extension("json.corrupt")).map_err(|error| describe(&path, error))?;
                    T::default()
                }
            },
            Err(error) if error.kind() == ErrorKind::NotFound => {
                let value = initial();
                write(&path, &value)?;
                value
            }
            Err(error) => return Err(describe(&path, error)),
        };
        Ok(Self { path, value: Mutex::new(value) })
    }

    pub fn get(&self) -> T {
        self.value.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    pub fn update(&self, change: impl FnOnce(&mut T)) -> Result<(), String> {
        let mut value = self.value.lock().unwrap_or_else(PoisonError::into_inner);
        let mut changed = value.clone();
        change(&mut changed);
        write(&self.path, &changed)?;
        *value = changed;
        Ok(())
    }
}

/// Through a second file, so that a crash never leaves half of one behind.
fn write(path: &Path, value: &impl Serialize) -> Result<(), String> {
    let text = serde_json::to_vec_pretty(value).map_err(|error| error.to_string())?;
    let temporary = path.with_extension("json.tmp");
    let folder = path.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(folder)
        .and_then(|()| fs::write(&temporary, text))
        .and_then(|()| fs::rename(&temporary, path))
        .map_err(|error| describe(path, error))
}

fn describe(path: &Path, error: std::io::Error) -> String {
    say!("{} tidak bisa disimpan atau dibaca: {}", "{} cannot be saved or read: {}", path.display(), error)
}

#[cfg(test)]
mod tests;
