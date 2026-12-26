use super::send;
use crate::{engine::Stop, params::Params};
use std::{
    io::{Read, Write},
    net::TcpListener,
    thread::{self, JoinHandle},
    time::Duration,
};

const NO_PAUSE: [Duration; 2] = [Duration::ZERO; 2];

/// Answers one request after another and gives back what it was sent.
fn serve(answers: &'static [&'static str]) -> (String, JoinHandle<Vec<String>>) {
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/a", server.local_addr().unwrap());
    let requests = thread::spawn(move || {
        let answer = |answer: &&str| {
            let mut stream = server.accept().unwrap().0;
            stream.set_read_timeout(Some(Duration::from_millis(200))).unwrap();
            let mut request = Vec::new();
            let _ = stream.read_to_end(&mut request);
            stream.write_all(answer.as_bytes()).unwrap();
            String::from_utf8_lossy(&request).into_owned()
        };
        answers.iter().map(answer).collect()
    });
    (address, requests)
}

fn params(pairs: &[(&str, &str)]) -> Params {
    pairs.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect()
}

#[test]
fn posts_json_with_headers_and_reads_the_answer() {
    let (url, requests) = serve(&["HTTP/1.1 200 OK\r\nContent-Length: 6\r\nConnection: close\r\n\r\n halo "]);
    let sent = params(&[("method", "POST"), ("url", &url), ("body", "{\"a\":1}"), ("headers", "X-Kunci: rahasia\n")]);
    assert_eq!(send(&sent, &NO_PAUSE, &Stop::default()).unwrap(), "halo");
    let request = requests.join().unwrap()[0].to_lowercase();
    assert!(request.starts_with("post /a http/1.1"), "{request}");
    assert!(request.contains("x-kunci: rahasia") && request.contains("application/json"));
    assert!(request.ends_with("{\"a\":1}"));
}

#[test]
fn tries_again_only_when_it_was_turned_away() {
    let busy = "HTTP/1.1 503 Busy\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
    let fine = "HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
    let (url, requests) = serve(Box::leak(Box::new([busy, fine])));
    send(&params(&[("method", "GET"), ("url", &url)]), &NO_PAUSE, &Stop::default()).unwrap();
    assert_eq!(requests.join().unwrap().len(), 2);

    let (url, requests) = serve(&["HTTP/1.1 500 Rusak\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"]);
    let error = send(&params(&[("method", "GET"), ("url", &url)]), &NO_PAUSE, &Stop::default()).unwrap_err();
    assert!(error.contains("500"));
    assert_eq!(requests.join().unwrap().len(), 1);
}

#[test]
fn never_repeats_a_secret_address_in_its_errors() {
    for url in ["http://127.0.0.1:9/kunci-rahasia", "ftp://kunci-rahasia", "http://kunci rahasia"] {
        let error = send(&params(&[("method", "GET"), ("url", url)]), &[], &Stop::default()).unwrap_err();
        assert!(!error.contains("rahasia"), "{error}");
    }
}

#[test]
fn does_not_follow_a_redirected_post() {
    let (url, _requests) = serve(&[
        "HTTP/1.1 302 Pindah\r\nLocation: http://127.0.0.1:9/\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
    ]);
    let error = send(&params(&[("method", "POST"), ("url", &url)]), &[], &Stop::default()).unwrap_err();
    assert!(error.contains("302"), "{error}");
}
