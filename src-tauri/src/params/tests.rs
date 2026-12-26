use super::{Params, Read, substitute};

fn params(pairs: &[(&str, &str)]) -> Params {
    pairs.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect()
}

#[test]
fn names_a_missing_param() {
    assert!(params(&[("title", " ")]).text("title").unwrap_err().contains("title"));
}

#[test]
fn rejects_numbers_outside_the_range() {
    let params = params(&[("percent", "101")]);
    assert!(params.number("percent", 0..=100).is_err());
    assert_eq!(params.number("percent", 0..=200), Ok(101));
}

#[test]
fn reads_times_as_minutes() {
    let params = params(&[("from", "07:30"), ("to", "24:00")]);
    assert_eq!(params.minutes("from"), Ok(450));
    assert!(params.minutes("to").is_err());
}

#[test]
fn missing_days_mean_every_day() {
    assert_eq!(params(&[]).days("days"), Ok([true; 7]));
    assert_eq!(params(&[("days", "MON, sun")]).days("days"), Ok([true, false, false, false, false, false, true]));
    assert!(params(&[("days", "SENIN")]).days("days").is_err());
}

#[test]
fn accepts_only_safe_variable_names() {
    assert!(params(&[("name", "jumlah_1")]).variable("name").is_ok());
    assert!(params(&[("name", "1jumlah")]).variable("name").is_err());
    assert!(params(&[("name", "trigger.path")]).variable("name").is_err());
}

#[test]
fn substitutes_known_names_only() {
    let values = params(&[("nama", "Gula {x}"), ("trigger.path", "C:\\a.pdf")]);
    let done = substitute(&params(&[("text", "{ nama } {trigger.path} {lain} {{nama} {")]), &values);
    assert_eq!(done["text"], "Gula {x} C:\\a.pdf {lain} {Gula {x} {");
}
