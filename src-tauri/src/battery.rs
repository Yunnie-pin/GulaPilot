use crate::params::{Params, Read};
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};

const UNKNOWN: u8 = 255;
const PLUGGED_IN: u8 = 1;

/// The level, if there is a battery, and whether the computer is plugged in.
pub fn read() -> (Option<i64>, bool) {
    let mut status = SYSTEM_POWER_STATUS::default();
    if unsafe { GetSystemPowerStatus(&mut status) }.is_err() {
        return (None, false);
    }
    let level = (status.BatteryLifePercent != UNKNOWN).then_some(i64::from(status.BatteryLifePercent));
    (level, status.ACLineStatus == PLUGGED_IN)
}

pub struct Threshold {
    above: bool,
    percent: i64,
}

impl Threshold {
    pub fn new(params: &Params) -> Result<Self, String> {
        let above = params.one_of("op", &["below", "above"])? == "above";
        Ok(Self { above, percent: params.number("percent", 0..=100)? })
    }

    pub fn matches(&self, level: i64) -> bool {
        if self.above { level > self.percent } else { level < self.percent }
    }
}

/// Notices the moment the threshold starts to match; the first reading is only a baseline.
pub struct Crossing {
    threshold: Threshold,
    matched: Option<bool>,
}

impl Crossing {
    pub fn new(params: &Params) -> Result<Self, String> {
        Ok(Self { threshold: Threshold::new(params)?, matched: None })
    }

    pub fn update(&mut self, level: i64) -> bool {
        let matches = self.threshold.matches(level);
        self.matched.replace(matches) == Some(false) && matches
    }
}

#[cfg(test)]
mod tests;
