use crate::{open::with_com, say};
use std::{
    ffi::OsStr,
    fs::{self, OpenOptions},
    os::windows::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::{ERROR_ALREADY_EXISTS, ERROR_FILE_EXISTS},
        Storage::FileSystem::{CopyFileW, MOVEFILE_COPY_ALLOWED, MoveFileExW},
        System::Com::{CLSCTX_ALL, CoCreateInstance},
        UI::Shell::{
            FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, FOF_WANTNUKEWARNING, FOFX_RECYCLEONDELETE, FileOperation,
            IFileOperation, IShellItem, SHCreateItemFromParsingName,
        },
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

/// A file with the same name is never overwritten: the new one becomes "laporan (2).pdf".
pub fn move_into(file: &Path, folder: &Path) -> Result<(), String> {
    let failed = |reason: String| say!("{} tidak bisa dipindah: {}", "{} cannot be moved: {}", file.display(), reason);
    let name = name_of(file).map_err(failed)?;
    fs::create_dir_all(folder).map_err(|error| failed(error.to_string()))?;
    if is_in(file, folder) {
        return Ok(());
    }
    place(folder, name, |target| move_to(file, target)).map(drop).map_err(failed)
}

pub fn copy_into(file: &Path, folder: &Path) -> Result<(), String> {
    let failed = |reason: String| say!("{} tidak bisa disalin: {}", "{} cannot be copied: {}", file.display(), reason);
    let name = name_of(file).map_err(failed)?;
    fs::create_dir_all(folder).map_err(|error| failed(error.to_string()))?;
    if is_in(file, folder) {
        return Err(failed(say!("file ini sudah ada di folder itu", "the file is already in that folder")));
    }
    let copy = |target: &Path| unsafe {
        CopyFileW(&HSTRING::from(file.as_os_str()), &HSTRING::from(target.as_os_str()), true)
    };
    place(folder, name, copy).map(drop).map_err(failed)
}

/// Keeps the extension, whether or not the new name has it.
pub fn rename(file: &Path, name: &str) -> Result<(), String> {
    let failed =
        |reason: String| say!("{} tidak bisa diganti namanya: {}", "{} cannot be renamed: {}", file.display(), reason);
    name_of(file).map_err(failed)?;
    let name = name.trim();
    if name.trim_matches('.').is_empty() || name.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|']) {
        return Err(failed(say!("nama '{name}' tidak bisa dipakai", "the name '{name}' cannot be used")));
    }
    let extension = file.extension().map(|extension| format!(".{}", extension.to_string_lossy())).unwrap_or_default();
    let has_extension = name.to_lowercase().ends_with(&extension.to_lowercase());
    let name = if has_extension { name.to_string() } else { format!("{name}{extension}") };
    let folder = file.parent().unwrap_or(Path::new(""));
    if file.file_name().is_some_and(|old| old.to_string_lossy() == name) {
        return Ok(());
    }
    let renamed = place(folder, OsStr::new(&name), |target| {
        remember(target);
        move_to(file, target)
    });
    renamed.map(drop).map_err(failed)
}

/// Asks before it deletes a file for good, on a drive without a Recycle Bin.
pub fn recycle(file: &Path) -> Result<(), String> {
    let failed = |reason: String| say!("{} tidak bisa dibuang: {}", "{} cannot be deleted: {}", file.display(), reason);
    name_of(file).map_err(failed)?;
    let recycle = || unsafe {
        let work: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL)?;
        work.SetOperationFlags(
            FOFX_RECYCLEONDELETE | FOF_WANTNUKEWARNING | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI,
        )?;
        let item: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(file.as_os_str()), None)?;
        work.DeleteItem(&item, None)?;
        work.PerformOperations()
    };
    with_com(recycle).map_err(|error| failed(error.message()))?;
    if file.exists() {
        return Err(failed(say!("Windows menolaknya", "Windows refused")));
    }
    Ok(())
}

fn name_of(file: &Path) -> Result<&OsStr, String> {
    let name = file.file_name().filter(|_| file.is_file());
    name.ok_or_else(|| say!("file tidak ada", "there is no such file"))
}

fn is_in(file: &Path, folder: &Path) -> bool {
    file.parent().and_then(|parent| parent.canonicalize().ok()) == folder.canonicalize().ok()
}

fn move_to(file: &Path, target: &Path) -> windows::core::Result<()> {
    let (file, target) = (HSTRING::from(file.as_os_str()), HSTRING::from(target.as_os_str()));
    unsafe { MoveFileExW(&file, &target, MOVEFILE_COPY_ALLOWED) }
}

/// Puts the file in the folder under the first name that is free.
fn place(folder: &Path, name: &OsStr, put: impl Fn(&Path) -> windows::core::Result<()>) -> Result<PathBuf, String> {
    let taken = [ERROR_ALREADY_EXISTS.to_hresult(), ERROR_FILE_EXISTS.to_hresult()];
    let path = Path::new(name);
    let stem = path.file_stem().unwrap_or(name).to_string_lossy();
    let extension = path.extension().map(|extension| format!(".{}", extension.to_string_lossy())).unwrap_or_default();
    let mut target = folder.join(name);
    for number in 2.. {
        match put(&target) {
            Ok(()) => break,
            Err(error) if taken.contains(&error.code()) => {
                target = folder.join(format!("{stem} ({number}){extension}"));
            }
            Err(error) => return Err(error.message()),
        }
    }
    Ok(target)
}

/// Files we renamed a moment ago.
static RENAMED: Mutex<Vec<(PathBuf, Instant)>> = Mutex::new(Vec::new());

const RENAMED_FOR: Duration = Duration::from_secs(10);

fn remember(file: &Path) {
    let mut renamed = RENAMED.lock().unwrap_or_else(PoisonError::into_inner);
    renamed.retain(|(_, since)| since.elapsed() < RENAMED_FOR);
    renamed.push((file.into(), Instant::now()));
}

/// Whether we just gave the file this name. It is not a new file then, or a macro would rename it again and again.
pub fn is_ours(file: &Path) -> bool {
    let renamed = RENAMED.lock().unwrap_or_else(PoisonError::into_inner);
    renamed.iter().any(|(path, since)| path == file && since.elapsed() < RENAMED_FOR)
}

/// Whether the file has contents and no other program is still writing it.
pub fn is_ready(file: &Path) -> bool {
    let alone = OpenOptions::new().read(true).share_mode(0).open(file);
    alone.and_then(|file| file.metadata()).is_ok_and(|data| data.len() > 0)
}

#[cfg(test)]
mod tests;
