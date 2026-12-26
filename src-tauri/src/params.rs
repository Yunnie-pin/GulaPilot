use crate::say;
use std::{collections::BTreeMap, ops::RangeInclusive};

pub type Params = BTreeMap<String, String>;

const DAYS: [&str; 7] = ["MON", "TUE", "WED", "THU", "FRI", "SAT", "SUN"];

pub trait Read {
    fn text(&self, key: &str) -> Result<&str, String>;
    fn number(&self, key: &str, range: RangeInclusive<i64>) -> Result<i64, String>;
    fn one_of<'a>(&self, key: &str, options: &[&'a str]) -> Result<&'a str, String>;
    /// Reads "HH:mm" as minutes since midnight.
    fn minutes(&self, key: &str) -> Result<u32, String>;
    /// Reads "MON,TUE,...", Monday first; a missing value means every day.
    fn days(&self, key: &str) -> Result<[bool; 7], String>;
    fn variable(&self, key: &str) -> Result<&str, String>;
}

impl Read for Params {
    fn text(&self, key: &str) -> Result<&str, String> {
        self.get(key)
            .map(|value| value.trim())
            .filter(|value| !value.is_empty())
            .ok_or_else(|| say!("'{key}' belum diisi", "'{key}' is empty"))
    }

    fn number(&self, key: &str, range: RangeInclusive<i64>) -> Result<i64, String> {
        let number = self.text(key)?.parse().ok().filter(|number| range.contains(number));
        number.ok_or_else(|| {
            let (from, to) = (range.start(), range.end());
            say!("'{key}' harus angka {from} sampai {to}", "'{key}' must be a number from {from} to {to}")
        })
    }

    fn one_of<'a>(&self, key: &str, options: &[&'a str]) -> Result<&'a str, String> {
        let value = self.text(key)?;
        let option = options.iter().find(|option| **option == value);
        option.copied().ok_or_else(|| {
            let options = options.join(", ");
            say!("'{key}' harus salah satu dari {options}", "'{key}' must be one of {options}")
        })
    }

    fn minutes(&self, key: &str) -> Result<u32, String> {
        let time = self.text(key)?.split_once(':').and_then(|(hours, minutes)| {
            let (hours, minutes) = (hours.parse::<u32>().ok()?, minutes.parse::<u32>().ok()?);
            (hours < 24 && minutes < 60).then_some(hours * 60 + minutes)
        });
        time.ok_or_else(|| say!("'{key}' harus seperti 07:30", "'{key}' must look like 07:30"))
    }

    fn days(&self, key: &str) -> Result<[bool; 7], String> {
        let Ok(text) = self.text(key) else { return Ok([true; 7]) };
        let mut days = [false; 7];
        for name in text.split(',').map(|name| name.trim().to_uppercase()) {
            let day = DAYS
                .iter()
                .position(|day| *day == name)
                .ok_or_else(|| say!("Hari '{name}' tidak dikenal", "Unknown day '{name}'"))?;
            days[day] = true;
        }
        Ok(days)
    }

    fn variable(&self, key: &str) -> Result<&str, String> {
        let name = self.text(key)?;
        let safe = name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            && !name.starts_with(|c: char| c.is_ascii_digit());
        safe.then_some(name).ok_or_else(|| {
            say!("'{key}' hanya boleh huruf, angka, dan _", "'{key}' may only use letters, digits and _")
        })
    }
}

/// Replaces each "{name}" with its value; unknown names stay as written. "{url:name}" and "{json:name}" insert a
/// value so that it cannot break the address or JSON text around it.
pub fn substitute(params: &Params, values: &Params) -> Params {
    params.iter().map(|(key, text)| (key.clone(), fill(text, values, &mut |_, _| {}))).collect()
}

/// Signs that end a quoted text in the Command Prompt or start something else.
const COMMAND_SIGNS: [char; 10] = ['"', '%', '!', '^', '&', '|', '<', '>', '\r', '\n'];

/// Like [`substitute`], but refuses a value, such as the name of a downloaded file, that would add to the command.
pub fn substitute_command(params: &Params, values: &Params) -> Result<Params, String> {
    let mut refused = None;
    let mut check = |name: &str, value: &str| {
        if value.contains(COMMAND_SIGNS) {
            refused = Some(name.to_string());
        }
    };
    let filled = params.iter().map(|(key, text)| (key.clone(), fill(text, values, &mut check))).collect();
    match refused {
        None => Ok(filled),
        Some(name) => Err(say!(
            "Isi '{name}' memuat tanda yang tidak aman di dalam perintah",
            "The value of '{name}' has a sign that is not safe in a command"
        )),
    }
}

/// The value of a placeholder, with its name.
fn look_up<'a>(placeholder: &'a str, values: &Params) -> Option<(&'a str, String)> {
    let escape = placeholder.split_once(':').and_then(|(escape, name)| {
        let escape: fn(&str) -> String = match escape.trim() {
            "url" => escape_url,
            "json" => escape_json,
            _ => return None,
        };
        Some((escape, name))
    });
    let name = escape.map_or(placeholder, |(_, name)| name).trim();
    let value = values.get(name)?;
    Some((name, escape.map_or_else(|| value.clone(), |(escape, _)| escape(value))))
}

fn escape_url(value: &str) -> String {
    let escape = |byte: u8| match byte {
        b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => char::from(byte).to_string(),
        _ => format!("%{byte:02X}"),
    };
    value.bytes().map(escape).collect()
}

fn escape_json(value: &str) -> String {
    let quoted = serde_json::Value::from(value).to_string();
    quoted[1..quoted.len() - 1].to_string()
}

fn fill(text: &str, values: &Params, used: &mut impl FnMut(&str, &str)) -> String {
    let mut filled = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        filled.push_str(&rest[..start]);
        rest = &rest[start..];
        let inner = &rest[1..];
        let end = inner.find(['{', '}']).filter(|end| inner[*end..].starts_with('}'));
        match end.and_then(|end| Some((end, look_up(&inner[..end], values)?))) {
            Some((end, (name, value))) => {
                used(name, &value);
                filled.push_str(&value);
                rest = &inner[end + 1..];
            }
            None => {
                filled.push('{');
                rest = inner;
            }
        }
    }
    filled + rest
}

#[cfg(test)]
mod tests;
