use super::{Schedule, now};
use crate::params::Params;

const DAY: u64 = 24 * 60;

fn schedule(time: &str, days: &str) -> Schedule {
    Schedule::new(&Params::from([("time".into(), time.into()), ("days".into(), days.into())])).unwrap()
}

/// Minutes since Monday 1 January 1601.
fn at(day: u64, hours: u64, minutes: u64) -> u64 {
    day * DAY + hours * 60 + minutes
}

#[test]
fn is_due_once_when_its_minute_passes() {
    let schedule = schedule("08:00", "");
    assert!(!schedule.is_due(at(0, 7, 58), at(0, 7, 59)));
    assert!(schedule.is_due(at(0, 7, 59), at(0, 8, 0)));
    assert!(schedule.is_due(at(0, 7, 59), at(0, 8, 1)));
    assert!(!schedule.is_due(at(0, 8, 0), at(0, 8, 1)));
}

#[test]
fn keeps_to_its_days_also_around_midnight() {
    let schedule = schedule("00:00", "TUE");
    assert!(schedule.is_due(at(0, 23, 59), at(1, 0, 0)));
    assert!(!schedule.is_due(at(1, 23, 59), at(2, 0, 0)));
}

#[test]
fn does_not_catch_up_after_a_long_sleep() {
    let schedule = schedule("08:00", "");
    assert!(schedule.is_due(at(0, 7, 0), at(0, 8, 5)));
    assert!(!schedule.is_due(at(0, 7, 0), at(0, 9, 0)));
    assert!(!schedule.is_due(at(0, 9, 0), at(0, 7, 0)));
}

#[test]
fn counts_from_a_monday() {
    let weekday = crate::conditions::Facts::now().weekday as u64;
    assert_eq!(now() / DAY % 7, weekday);
}
