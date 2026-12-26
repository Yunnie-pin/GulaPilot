use super::{Params, Read, substitute, substitute_command};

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
    assert!(params(&[("name", "total_1")]).variable("name").is_ok());
    assert!(params(&[("name", "1total")]).variable("name").is_err());
    assert!(params(&[("name", "trigger.path")]).variable("name").is_err());
}

#[test]
fn substitutes_known_names_only() {
    let values = params(&[("name", "Gula {x}"), ("trigger.path", "C:\\a.pdf")]);
    let done = substitute(&params(&[("text", "{ name } {trigger.path} {other} {{name} {")]), &values);
    assert_eq!(done["text"], "Gula {x} C:\\a.pdf {other} {Gula {x} {");
}

#[test]
fn inserts_values_safely_into_addresses_and_json() {
    let values = params(&[("content", "a b&\"c\"\n")]);
    let filled = substitute(
        &params(&[("url", "https://x.id/?q={url:content}"), ("body", "{\"t\":\"{json:content}\"}")]),
        &values,
    );
    assert_eq!(filled["url"], "https://x.id/?q=a%20b%26%22c%22%0A");
    assert_eq!(filled["body"], r#"{"t":"a b&\"c\"\n"}"#);
}

#[test]
fn keeps_a_value_from_adding_to_a_command() {
    let command = params(&[("command", "type \"{trigger.name}\"")]);
    let named = |name: &str| substitute_command(&command, &params(&[("trigger.name", name), ("other", "a & b")]));
    assert_eq!(named("report (2).pdf").unwrap()["command"], "type \"report (2).pdf\"");
    for name in ["a & del b", "a\" & del b", "%PATH%", "a|b", "a^b", "a\nb", "a!b", "a>b"] {
        assert!(named(name).unwrap_err().contains("trigger.name"), "{name}");
    }
}
