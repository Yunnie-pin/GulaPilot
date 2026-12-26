//! Files that only this Windows account can read back.

use std::{fs, io::ErrorKind, path::Path, slice};
use windows::{
    Win32::{
        Foundation::{HLOCAL, LocalFree},
        Security::Cryptography::{CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData},
    },
    core::PCWSTR,
};

pub fn save(path: &Path, secret: &[u8]) -> Result<(), String> {
    let encrypted = convert(secret, |from, to| unsafe {
        CryptProtectData(from, PCWSTR::null(), None, None, None, CRYPTPROTECT_UI_FORBIDDEN, to)
    });
    let encrypted = encrypted.map_err(|error| error.message())?;
    fs::create_dir_all(path.parent().unwrap_or(Path::new(".")))
        .and_then(|()| fs::write(path, encrypted))
        .map_err(|error| error.to_string())
}

/// Nothing when there is none, or when it was encrypted for another account.
pub fn load(path: &Path) -> Option<Vec<u8>> {
    let encrypted = fs::read(path).ok()?;
    convert(&encrypted, |from, to| unsafe {
        CryptUnprotectData(from, None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, to)
    })
    .ok()
}

pub fn forget(path: &Path) -> Result<(), String> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(error.to_string()),
        _ => Ok(()),
    }
}

fn convert(
    bytes: &[u8],
    work: impl FnOnce(*const CRYPT_INTEGER_BLOB, *mut CRYPT_INTEGER_BLOB) -> windows::core::Result<()>,
) -> windows::core::Result<Vec<u8>> {
    let from = CRYPT_INTEGER_BLOB { cbData: bytes.len() as u32, pbData: bytes.as_ptr().cast_mut() };
    let mut to = CRYPT_INTEGER_BLOB::default();
    work(&from, &mut to)?;
    // Windows made this copy, and leaves it to us to free it.
    unsafe {
        let converted = slice::from_raw_parts(to.pbData, to.cbData as usize).to_vec();
        LocalFree(Some(HLOCAL(to.pbData.cast())));
        Ok(converted)
    }
}

#[cfg(test)]
mod tests;
