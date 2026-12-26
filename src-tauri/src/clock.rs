use crate::params::{Params, Read};
use windows::Win32::{
    Foundation::FILETIME, System::SystemInformation::GetLocalTime, System::Time::SystemTimeToFileTime,
};

const DAY: u64 = 24 * 60;
const TICKS_PER_MINUTE: u64 = 60 * 10_000_000;

/// A time missed for longer, for example while the computer slept, is not made up for.
const LATEST: u64 = 10;

/// The local time in minutes since 1 January 1601, a Monday.
pub fn now() -> u64 {
    let mut time = FILETIME::default();
    let _ = unsafe { SystemTimeToFileTime(&GetLocalTime(), &mut time) };
    (u64::from(time.dwHighDateTime) << 32 | u64::from(time.dwLowDateTime)) / TICKS_PER_MINUTE
}

pub struct Schedule {
    minute: u64,
    days: [bool; 7],
}

impl Schedule {
    pub fn new(params: &Params) -> Result<Self, String> {
        Ok(Self { minute: params.minutes("time")?.into(), days: params.days("days")? })
    }

    /// Whether its time passed after `before`, up to and including `now`.
    pub fn is_due(&self, before: u64, now: u64) -> bool {
        (before.max(now.saturating_sub(LATEST)) + 1..=now)
            .any(|minute| minute % DAY == self.minute && self.days[(minute / DAY % 7) as usize])
    }
}

#[cfg(test)]
mod tests;
