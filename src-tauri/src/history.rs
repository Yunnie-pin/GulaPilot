use crate::engine::{Progress, Report};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

pub const LIMIT: usize = 500;

/// One line of the history.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    /// Milliseconds since 1970.
    pub at: u64,
    pub id: String,
    pub name: String,
    pub trigger: Option<String>,
    /// What the trigger was about, such as the name of a file.
    pub detail: Option<String>,
    pub millis: u64,
    pub result: Progress,
}

impl Entry {
    pub fn new(report: &Report) -> Self {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
        let detail = ["trigger.name", "trigger.percent"].iter().find_map(|name| report.values.get(*name));
        Self {
            at: now.saturating_sub(report.time).as_millis() as u64,
            id: report.found.id.clone(),
            name: report.found.name.clone(),
            trigger: report.trigger.map(|trigger| trigger.kind.clone()),
            detail: detail.cloned(),
            millis: report.time.as_millis() as u64,
            result: report.progress.clone(),
        }
    }
}

/// Newest first.
pub fn add(entries: &mut Vec<Entry>, entry: Entry) {
    entries.insert(0, entry);
    entries.truncate(LIMIT);
}

#[cfg(test)]
mod tests;
