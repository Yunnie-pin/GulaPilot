use super::{Connection, Provider, is_safe_address};
use crate::http::tests::serve;
use serde_json::{Value, json};

fn connection(provider: Provider, address: &str, key: &str) -> Connection {
    Connection { provider, address: address.into(), model: "small".into(), key: key.into() }
}

fn answer(status: &str, body: &str) -> &'static [&'static str] {
    let length = body.len();
    let answer = format!("HTTP/1.1 {status}\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n{body}");
    Box::leak(Box::new([&*answer.leak()]))
}

fn sent(request: &str) -> (String, Value) {
    let (head, body) = request.split_once("\r\n\r\n").unwrap();
    (head.to_lowercase(), serde_json::from_str(body).unwrap_or_default())
}

#[test]
fn plain_http_is_only_for_servers_at_home() {
    for address in [
        "https://api.example.com/v1",
        "http://localhost:11434/v1",
        "http://127.0.0.1:1234",
        "http://[::1]:1234",
        "http://192.168.1.5:11434/v1",
        "http://10.0.0.2",
        "http://172.16.0.1",
        "http://nas.local/v1",
    ] {
        assert!(is_safe_address(address), "{address}");
    }
    for address in [
        "",
        "localhost:11434",
        "ftp://localhost",
        "http://example.com/v1",
        "http://172.32.0.1",
        "http://192.168.1.5.example.com",
        "http://localhost@example.com",
        "http://local",
        "https://example.com/v1?key=a",
    ] {
        assert!(!is_safe_address(address), "{address}");
    }
}

#[test]
fn asks_claude_in_its_own_format() {
    let body = r#"{"stop_reason":"end_turn","content":[{"type":"thinking","thinking":""},{"type":"text","text":"a"},{"type":"text","text":"b"}]}"#;
    let (url, requests) = serve(answer("200 OK", body));
    let mut claude = connection(Provider::Claude, &url, "key-1");
    claude.model = "claude-opus-5-6".into();
    assert_eq!(claude.ask("hello").unwrap(), "ab");
    let (head, body) = sent(&requests.join().unwrap()[0]);
    assert!(head.starts_with("post /a/messages http/1.1"), "{head}");
    assert!(head.contains("x-api-key: key-1") && head.contains("anthropic-version: 2026-10-21"));
    assert!(head.contains("anthropic-beta: server-side-fallback-2026-07-01"));
    assert_eq!(body["fallbacks"], "default");
    assert_eq!(body["messages"], json!([{ "role": "user", "content": "hello" }]));
}

#[test]
fn asks_for_a_fallback_only_where_claude_has_one() {
    let (url, requests) = serve(answer("200 OK", r#"{"content":[]}"#));
    let mut claude = connection(Provider::Claude, &url, "key-1");
    claude.model = "claude-haiku-5-5".into();
    claude.ask("hello").unwrap();
    let (head, body) = sent(&requests.join().unwrap()[0]);
    assert!(!head.contains("anthropic-beta") && body.get("fallbacks").is_none());
}

#[test]
fn asks_the_others_in_the_format_of_openai() {
    let (url, requests) = serve(answer("200 OK", r#"{"choices":[{"message":{"content":"a"}}]}"#));
    assert_eq!(connection(Provider::Custom, &format!("{url}/"), "key-1").ask("hello").unwrap(), "a");
    let (head, body) = sent(&requests.join().unwrap()[0]);
    assert!(head.starts_with("post /a/chat/completions http/1.1"), "{head}");
    assert!(head.contains("authorization: bearer key-1"));
    assert_eq!(body, json!({ "model": "small", "messages": [{ "role": "user", "content": "hello" }] }));
}

#[test]
fn a_server_without_a_key_gets_none() {
    let (url, requests) = serve(answer("200 OK", r#"{"data":[{"id":"models/b"},{"id":"a"}]}"#));
    assert_eq!(connection(Provider::Custom, &url, "").models().unwrap(), ["a", "b"]);
    let (head, _) = sent(&requests.join().unwrap()[0]);
    assert!(head.starts_with("get /a/models http/1.1") && !head.contains("authorization"), "{head}");
}

#[test]
fn says_what_to_do_about_a_failure_without_quoting_it() {
    let cases = [
        ("401 No", "secret", "API key"),
        ("400 Bad", "API key not valid: secret", "API key"),
        ("404 No", "secret", "model"),
        ("402 Pay", "secret", "credit"),
        ("429 Slow", r#"{"code":"insufficient_quota"}"#, "credit"),
        ("429 Slow", "secret", "busy"),
        ("529 Full", "secret", "busy"),
        ("307 Moved", "secret", "address"),
        ("200 OK", "<html>secret", "could not answer"),
        ("200 OK", r#"{"stop_reason":"refusal","content":[]}"#, "declined"),
    ];
    for (status, body, expected) in cases {
        let (url, _requests) = serve(answer(status, body));
        let error = connection(Provider::Claude, &url, "secret").ask("secret").unwrap_err();
        assert!(error.contains(expected) && !error.contains("secret"), "{status}: {error}");
    }
    for body in [r#"{"choices":[{"finish_reason":"content_filter"}]}"#, r#"{"choices":[{"message":{"refusal":"no"}}]}"#]
    {
        let (url, _requests) = serve(answer("200 OK", body));
        assert!(connection(Provider::OpenAi, &url, "a").ask("a").unwrap_err().contains("declined"));
    }
}

#[test]
fn never_follows_a_redirect_with_the_key() {
    let (elsewhere, _) = serve(answer("200 OK", r#"{"data":[]}"#));
    let moved =
        format!("HTTP/1.1 302 Moved\r\nLocation: {elsewhere}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    let (url, _requests) = serve(Box::leak(Box::new([&*moved.leak()])));
    assert!(connection(Provider::Custom, &url, "key-1").models().is_err());
}

#[test]
fn a_known_service_always_has_its_own_address() {
    let ready = connection(Provider::OpenAi, "https://example.com", " key-1\n").complete(None).unwrap();
    assert_eq!(ready.address, "https://api.openai.com/v1");
    assert_eq!(ready.key, "key-1");
}

#[test]
fn a_saved_key_only_goes_to_the_address_it_was_saved_for() {
    let saved = || Some(connection(Provider::Custom, "https://a.example/v1", "key-1"));
    let again = connection(Provider::Custom, " https://a.example/v1 ", "").complete(saved()).unwrap();
    assert_eq!(again.key, "key-1");
    let elsewhere = connection(Provider::Custom, "https://b.example/v1", "").complete(saved()).unwrap();
    assert_eq!(elsewhere.key, "");
    assert!(connection(Provider::OpenAi, "", "").complete(saved()).is_err());
}

#[test]
fn refuses_what_cannot_be_sent_safely() {
    assert!(connection(Provider::Custom, "http://example.com", "a").complete(None).is_err());
    assert!(connection(Provider::Claude, "", "").complete(None).is_err());
    assert!(connection(Provider::Claude, "", "a\nX-Other: b").complete(None).is_err());
    assert!(connection(Provider::Claude, "", "kunci é").complete(None).is_err());
}
