use windows::{
    Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW},
    core::HSTRING,
};

const REMOTE: u32 = 4;

/// The drives of this computer, one bit for each letter. Network drives come and go with the connection.
pub fn read() -> u32 {
    let drives = unsafe { GetLogicalDrives() };
    letters(drives)
        .filter(|letter| unsafe { GetDriveTypeW(&HSTRING::from(root(*letter))) } != REMOTE)
        .fold(0, |local, letter| local | 1 << (letter as u8 - b'A'))
}

fn letters(drives: u32) -> impl Iterator<Item = char> {
    ('A'..='Z').enumerate().filter(move |(bit, _)| drives >> bit & 1 == 1).map(|(_, letter)| letter)
}

/// The letters that were added and removed.
pub fn changes(before: u32, after: u32) -> (Vec<char>, Vec<char>) {
    (letters(after & !before).collect(), letters(before & !after).collect())
}

pub fn root(letter: char) -> String {
    format!("{letter}:\\")
}

/// The name the user gave the drive, with its letter.
pub fn name(letter: char) -> String {
    let mut label = [0u16; 64];
    let read = unsafe { GetVolumeInformationW(&HSTRING::from(root(letter)), Some(&mut label), None, None, None, None) };
    let label = String::from_utf16_lossy(&label);
    let label = label.trim_end_matches('\0');
    if read.is_err() || label.is_empty() { format!("{letter}:") } else { format!("{label} ({letter}:)") }
}

#[cfg(test)]
mod tests;
