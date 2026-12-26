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
        self.get(key).map(|value| value.trim()).filter(|value| !value.is_empty()).ok_or(format!("'{key}' belum diisi"))
    }

    fn number(&self, key: &str, range: RangeInclusive<i64>) -> Result<i64, String> {
        let number = self.text(key)?.parse().ok().filter(|number| range.contains(number));
        number.ok_or(format!("'{key}' harus angka {} sampai {}", range.start(), range.end()))
    }

    fn one_of<'a>(&self, key: &str, options: &[&'a str]) -> Result<&'a str, String> {
        let value = self.text(key)?;
        let option = options.iter().find(|option| **option == value);
        option.copied().ok_or(format!("'{key}' harus salah satu dari {}", options.join(", ")))
    }

    fn minutes(&self, key: &str) -> Result<u32, String> {
        let time = self.text(key)?.split_once(':').and_then(|(hours, minutes)| {
            let (hours, minutes) = (hours.parse::<u32>().ok()?, minutes.parse::<u32>().ok()?);
            (hours < 24 && minutes < 60).then_some(hours * 60 + minutes)
        });
        time.ok_or(format!("'{key}' harus seperti 07:30"))
    }

    fn days(&self, key: &str) -> Result<[bool; 7], String> {
        let Ok(text) = self.text(key) else { return Ok([true; 7]) };
        let mut days = [false; 7];
        for name in text.split(',').map(|name| name.trim().to_uppercase()) {
            let day = DAYS.iter().position(|day| *day == name).ok_or(format!("Hari '{name}' tidak dikenal"))?;
            days[day] = true;
        }
        Ok(days)
    }

    fn variable(&self, key: &str) -> Result<&str, String> {
        let name = self.text(key)?;
        let safe = name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            && !name.starts_with(|c: char| c.is_ascii_digit());
        safe.then_some(name).ok_or(format!("'{key}' hanya boleh huruf, angka, dan _"))
    }
}

/// Replaces each "{name}" with its value; unknown names stay as written.
pub fn substitute(params: &Params, values: &Params) -> Params {
    params.iter().map(|(key, text)| (key.clone(), fill(text, values))).collect()
}

fn fill(text: &str, values: &Params) -> String {
    let mut filled = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        filled.push_str(&rest[..start]);
        rest = &rest[start..];
        let inner = &rest[1..];
        let end = inner.find(['{', '}']).filter(|end| inner[*end..].starts_with('}'));
        match end.and_then(|end| Some((end, values.get(inner[..end].trim())?))) {
            Some((end, value)) => {
                filled.push_str(value);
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
