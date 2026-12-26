use crate::{
    battery, layout,
    model::Step,
    params::{Params, Read},
    say,
};
use std::cmp::Ordering;
use windows::Win32::System::SystemInformation::GetLocalTime;

/// What the conditions are checked against.
pub struct Facts {
    /// Monday is 0.
    pub weekday: usize,
    pub minutes: u32,
    pub battery: Option<i64>,
    pub charging: bool,
    /// The program the user is working in.
    pub front: Option<String>,
}

impl Facts {
    pub fn now() -> Self {
        let time = unsafe { GetLocalTime() };
        let (battery, charging) = battery::read();
        Self {
            weekday: (usize::from(time.wDayOfWeek) + 6) % 7,
            minutes: u32::from(time.wHour) * 60 + u32::from(time.wMinute),
            battery,
            charging,
            front: layout::front_program(),
        }
    }
}

pub fn holds(condition: &Step, facts: &Facts, variables: &Params) -> Result<bool, String> {
    let params = &condition.params;
    match condition.kind.as_str() {
        "day_of_week" => Ok(params.days("days")?[facts.weekday]),
        "time_range" => {
            let (from, to, now) = (params.minutes("from")?, params.minutes("to")?, facts.minutes);
            Ok(if from <= to { (from..to).contains(&now) } else { now >= from || now < to })
        }
        "battery_level" => {
            let level = facts
                .battery
                .ok_or_else(|| say!("Komputer ini tidak punya baterai", "This computer has no battery"))?;
            Ok(battery::Threshold::new(params)?.matches(level))
        }
        "charging_state" => Ok(facts.charging == (params.one_of("state", &["charging", "discharging"])? == "charging")),
        "program_active" => {
            let program = params.text("program")?;
            Ok(facts.front.as_ref().is_some_and(|front| front.eq_ignore_ascii_case(program)))
        }
        "variable" => compare(params, variables),
        kind => Err(say!(
            "Syarat '{kind}' tidak tersedia di komputer",
            "The condition '{kind}' is not available on a computer"
        )),
    }
}

/// Numbers compare as numbers. A variable never set is both empty and 0, like a new counter.
fn compare(params: &Params, variables: &Params) -> Result<bool, String> {
    let actual = variables.get(params.variable("name")?);
    let expected = params.get("value").map_or("", String::as_str);
    let number = |text: &str| text.trim().parse::<f64>().ok();
    let order = number(actual.map_or("0", String::as_str))
        .zip(number(expected))
        .and_then(|(actual, expected)| actual.partial_cmp(&expected));
    let equal = actual.map_or("", String::as_str) == expected || order == Some(Ordering::Equal);
    let ordered = || order.ok_or_else(|| say!("Hanya angka yang bisa dibandingkan", "Only numbers can be compared"));
    match params.one_of("op", &["equals", "not_equals", "greater", "less"])? {
        "equals" => Ok(equal),
        "not_equals" => Ok(!equal),
        "greater" => Ok(ordered()?.is_gt()),
        _ => Ok(ordered()?.is_lt()),
    }
}

#[cfg(test)]
mod tests;
