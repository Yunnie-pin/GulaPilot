use super::{Facts, holds};
use crate::{model::Step, params::Params};

const MONDAY_NIGHT: Facts = Facts { weekday: 0, minutes: 23 * 60, battery: Some(30), charging: false, front: None };

fn check(kind: &str, pairs: &[(&str, &str)], facts: &Facts) -> Result<bool, String> {
    let variables = Params::from([("jumlah".into(), "10".into()), ("mode".into(), "kerja".into())]);
    holds(&Step::new(kind, pairs), facts, &variables)
}

#[test]
fn checks_the_day() {
    assert_eq!(check("day_of_week", &[("days", "MON,TUE")], &MONDAY_NIGHT), Ok(true));
    assert_eq!(check("day_of_week", &[("days", "SAT")], &MONDAY_NIGHT), Ok(false));
}

#[test]
fn time_ranges_may_cross_midnight() {
    assert_eq!(check("time_range", &[("from", "22:00"), ("to", "06:00")], &MONDAY_NIGHT), Ok(true));
    assert_eq!(check("time_range", &[("from", "08:00"), ("to", "17:00")], &MONDAY_NIGHT), Ok(false));
    assert_eq!(check("time_range", &[("from", "08:00"), ("to", "23:00")], &MONDAY_NIGHT), Ok(false));
}

#[test]
fn checks_the_battery() {
    assert_eq!(check("battery_level", &[("op", "below"), ("percent", "40")], &MONDAY_NIGHT), Ok(true));
    assert_eq!(check("battery_level", &[("op", "above"), ("percent", "30")], &MONDAY_NIGHT), Ok(false));
    assert_eq!(check("charging_state", &[("state", "discharging")], &MONDAY_NIGHT), Ok(true));
}

#[test]
fn a_computer_without_a_battery_cannot_answer() {
    let desktop = Facts { battery: None, ..MONDAY_NIGHT };
    assert!(check("battery_level", &[("op", "below"), ("percent", "40")], &desktop).is_err());
}

#[test]
fn compares_variables_as_numbers_or_text() {
    assert_eq!(check("variable", &[("name", "jumlah"), ("op", "greater"), ("value", "9")], &MONDAY_NIGHT), Ok(true));
    assert_eq!(check("variable", &[("name", "jumlah"), ("op", "equals"), ("value", "10.0")], &MONDAY_NIGHT), Ok(true));
    assert_eq!(
        check("variable", &[("name", "mode"), ("op", "not_equals"), ("value", "kerja")], &MONDAY_NIGHT),
        Ok(false)
    );
    assert_eq!(check("variable", &[("name", "belum_ada"), ("op", "less"), ("value", "1")], &MONDAY_NIGHT), Ok(true));
    assert!(check("variable", &[("name", "mode"), ("op", "less"), ("value", "1")], &MONDAY_NIGHT).is_err());
}

#[test]
fn unknown_conditions_are_errors() {
    assert!(check("wifi_state", &[], &MONDAY_NIGHT).is_err());
}

#[test]
fn knows_the_program_in_front() {
    let coding = Facts { front: Some("Code.exe".into()), ..MONDAY_NIGHT };
    assert_eq!(check("program_active", &[("program", "code.EXE")], &coding), Ok(true));
    assert_eq!(check("program_active", &[("program", "Zoom.exe")], &coding), Ok(false));
    assert_eq!(check("program_active", &[("program", "Zoom.exe")], &MONDAY_NIGHT), Ok(false));
}
