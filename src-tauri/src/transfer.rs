//! The file that GulaPilot and GulaMacro both export and import.

use crate::{model::Macro, say};
use serde::{Deserialize, Serialize};

const FORMAT: u32 = 1;

#[derive(Serialize)]
struct Written {
    format: u32,
    macros: Vec<Macro>,
}

#[derive(Deserialize)]
struct Header {
    format: u32,
}

#[derive(Deserialize)]
struct Contents {
    macros: Vec<Macro>,
}

/// Without workspaces, whose ids mean nothing elsewhere.
pub fn write(macros: Vec<Macro>) -> String {
    let macros = macros.into_iter().map(|content| Macro { workspace: None, ..content }).collect();
    serde_json::to_string_pretty(&Written { format: FORMAT, macros }).unwrap_or_default()
}

/// The macros are turned off, so that nothing runs before the user has looked at it.
pub fn read(text: &[u8]) -> Result<Vec<Macro>, String> {
    let text = text.strip_prefix("\u{feff}".as_bytes()).unwrap_or(text);
    let unreadable = |_| {
        say!(
            "File ini bukan cadangan dari GulaPilot atau GulaMacro",
            "This file is not an export of GulaPilot or GulaMacro"
        )
    };
    let header: Header = serde_json::from_slice(text).map_err(unreadable)?;
    if header.format != FORMAT {
        return Err(say!(
            "File ini dibuat oleh versi yang lebih baru. Perbarui GulaPilot dulu",
            "A newer version made this file. Update GulaPilot first"
        ));
    }
    let contents: Contents = serde_json::from_slice(text).map_err(unreadable)?;
    if contents.macros.is_empty() {
        return Err(say!("File ini kosong, tidak ada makro di dalamnya", "This file is empty, it holds no macros"));
    }
    Ok(contents.macros.into_iter().map(|content| Macro { enabled: false, workspace: None, ..content }).collect())
}

#[cfg(test)]
mod tests;
