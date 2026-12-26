use std::{
    fs::{self, OpenOptions},
    os::windows::fs::OpenOptionsExt,
    path::Path,
};
use windows::{
    Win32::{
        Foundation::{ERROR_ALREADY_EXISTS, ERROR_FILE_EXISTS},
        Storage::FileSystem::{MOVEFILE_COPY_ALLOWED, MoveFileExW},
    },
    core::HSTRING,
};

/// Patterns such as "*.jpg; *.png"; an empty one matches every name.
pub fn matches(patterns: &str, name: &str) -> bool {
    let name = name.to_lowercase();
    let mut patterns = patterns.split(';').map(str::trim).filter(|pattern| !pattern.is_empty()).peekable();
    patterns.peek().is_none() || patterns.any(|pattern| matches_one(&pattern.to_lowercase(), &name))
}

fn matches_one(pattern: &str, name: &str) -> bool {
    match pattern.split_once('*') {
        None => pattern == name,
        Some((start, rest)) => name.strip_prefix(start).is_some_and(|name| {
            name.char_indices().map(|(at, _)| at).chain([name.len()]).any(|at| matches_one(rest, &name[at..]))
        }),
    }
}

/// A name that is taken gets a number: "laporan (2).pdf".
pub fn move_into(file: &Path, folder: &Path) -> Result<(), String> {
    let failed = |reason: String| format!("{} tidak bisa dipindah: {reason}", file.display());
    let name = file.file_name().filter(|_| file.is_file()).ok_or_else(|| failed("file tidak ada".into()))?;
    fs::create_dir_all(folder).map_err(|error| failed(error.to_string()))?;
    let is_there = file.parent().and_then(|parent| parent.canonicalize().ok()) == folder.canonicalize().ok();
    if is_there {
        return Ok(());
    }

    let stem = file.file_stem().unwrap_or(name).to_string_lossy();
    let extension = file.extension().map(|extension| format!(".{}", extension.to_string_lossy())).unwrap_or_default();
    let mut target = folder.join(name);
    for number in 2.. {
        let moved = unsafe {
            MoveFileExW(&HSTRING::from(file.as_os_str()), &HSTRING::from(target.as_os_str()), MOVEFILE_COPY_ALLOWED)
        };
        match moved {
            Ok(()) => break,
            Err(error)
                if [ERROR_ALREADY_EXISTS.to_hresult(), ERROR_FILE_EXISTS.to_hresult()].contains(&error.code()) =>
            {
                target = folder.join(format!("{stem} ({number}){extension}"));
            }
            Err(error) => return Err(failed(error.message())),
        }
    }
    Ok(())
}

/// Whether the file has contents and no other program is still writing it.
pub fn is_ready(file: &Path) -> bool {
    let alone = OpenOptions::new().read(true).share_mode(0).open(file);
    alone.and_then(|file| file.metadata()).is_ok_and(|data| data.len() > 0)
}

#[cfg(test)]
mod tests;
