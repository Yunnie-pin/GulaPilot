use crate::{
    engine::Stop,
    params::{Params, Read as _},
    say,
};
use std::{
    io::{ErrorKind, Read},
    time::Duration,
};
use ureq::{
    Agent, Error, Timeout,
    http::Request,
    tls::{RootCerts, TlsConfig, TlsProvider},
};

/// Between the attempts, when the server cannot have acted on the request yet.
pub const PAUSES: [Duration; 2] = [Duration::from_secs(3), Duration::from_secs(12)];

const CONNECT_TIME: Duration = Duration::from_secs(10);
const WHOLE_TIME: Duration = Duration::from_secs(30);
const ANSWER_LENGTH: usize = 8 * 1024;
const TURNED_AWAY: [u16; 2] = [429, 503];

struct Answer {
    status: u16,
    text: String,
}

/// Returns the start of the answer. Addresses, headers and contents may hold passwords, so errors never quote them.
pub fn send(params: &Params, pauses: &[Duration], stop: &Stop) -> Result<String, String> {
    let request = Prepared::new(params)?;
    let mut answer = request.send();
    for pause in pauses {
        let turned_away = match &answer {
            Ok(answer) => TURNED_AWAY.contains(&answer.status),
            Err(error) => is_not_connected(error),
        };
        if !turned_away || stop.wait(*pause) {
            break;
        }
        answer = request.send();
    }
    match answer.map_err(|error| explain(&error))? {
        Answer { status: 200..=299, text } => Ok(text),
        Answer { status, .. } => Err(say!("Server menjawab {status}", "The server answered {status}")),
    }
}

pub fn agent(connect_time: Duration, whole_time: Duration, redirects: u32) -> Agent {
    let tls = TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build();
    Agent::config_builder()
        .tls_config(tls)
        .http_status_as_error(false)
        .timeout_connect(Some(connect_time))
        .timeout_global(Some(whole_time))
        .max_redirects(redirects)
        .max_redirects_will_error(false)
        .build()
        .into()
}

struct Prepared<'a> {
    agent: Agent,
    method: &'a str,
    url: &'a str,
    headers: Vec<(&'a str, &'a str)>,
    body: &'a str,
}

impl<'a> Prepared<'a> {
    fn new(params: &'a Params) -> Result<Self, String> {
        let method = params.one_of("method", &["GET", "POST"])?;
        let url = params.text("url")?;
        let scheme = url.split_once("://").map(|(scheme, _)| scheme.to_lowercase());
        if !matches!(scheme.as_deref(), Some("http" | "https")) {
            return Err(say!(
                "Alamatnya harus diawali http:// atau https://",
                "The address must start with http:// or https://"
            ));
        }
        let text = |key: &str| params.get(key).map_or("", String::as_str);
        let headers = text("headers").lines().filter(|line| !line.trim().is_empty()).map(|line| {
            let (name, value) = line.split_once(':').ok_or_else(invalid)?;
            Ok((name.trim(), value.trim()))
        });
        // A redirected POST would be sent again without its contents.
        let agent = agent(CONNECT_TIME, WHOLE_TIME, if method == "POST" { 0 } else { 5 });
        Ok(Self { agent, method, url, headers: headers.collect::<Result<_, String>>()?, body: text("body") })
    }

    fn send(&self) -> Result<Answer, Error> {
        let mut request = Request::builder().method(self.method).uri(self.url);
        let is_typed = self.headers.iter().any(|(name, _)| name.eq_ignore_ascii_case("content-type"));
        if self.method == "POST" && !is_typed {
            let is_json = self.body.trim_start().starts_with(['{', '[']);
            let kind = if is_json { "application/json" } else { "application/x-www-form-urlencoded" };
            request = request.header("Content-Type", format!("{kind}; charset=utf-8"));
        }
        for (name, value) in &self.headers {
            request = request.header(*name, *value);
        }
        let mut answer = match self.method {
            "POST" => self.agent.run(request.body(self.body)?)?,
            _ => self.agent.run(request.body(())?)?,
        };
        let mut text = Vec::new();
        answer.body_mut().as_reader().take(4 * ANSWER_LENGTH as u64).read_to_end(&mut text)?;
        let text: String = String::from_utf8_lossy(&text).trim().chars().take(ANSWER_LENGTH).collect();
        Ok(Answer { status: answer.status().as_u16(), text })
    }
}

fn is_not_connected(error: &Error) -> bool {
    match error {
        Error::HostNotFound | Error::ConnectionFailed | Error::Timeout(Timeout::Resolve | Timeout::Connect) => true,
        Error::Io(error) => error.kind() == ErrorKind::ConnectionRefused,
        _ => false,
    }
}

fn invalid() -> String {
    say!("Alamat atau header-nya tidak benar", "The address or a header is not valid")
}

fn explain(error: &Error) -> String {
    match error {
        Error::Http(_) | Error::BadUri(_) => invalid(),
        Error::Timeout(_) => say!("Server tidak menjawab tepat waktu", "The server did not answer in time"),
        Error::HostNotFound => {
            say!("Server tidak ditemukan, atau tidak ada internet", "Server not found, or no internet connection")
        }
        Error::Tls(_) | Error::NativeTls(_) => {
            say!("Tidak ada sambungan aman ke server", "No secure connection to the server")
        }
        _ => say!("Server tidak bisa dihubungi", "Could not reach the server"),
    }
}

#[cfg(test)]
pub mod tests;
