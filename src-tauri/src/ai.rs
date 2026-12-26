//! Asks the AI service that the user connected.

use crate::{http, say};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{io::Read, net::Ipv4Addr, time::Duration};
use ureq::{
    Error,
    http::{Request, Uri},
};

const CONNECT_TIME: Duration = Duration::from_secs(15);
/// A model on the user's own computer can take minutes.
const ANSWER_TIME: Duration = Duration::from_secs(300);
/// Some services list hundreds of models.
const ANSWER_SIZE: u64 = 8 * 1024 * 1024;

/// Claude models that can hand a request declined by mistake to another model.
const WITH_FALLBACK: [&str; 7] = [
    "claude-opus-5-6",
    "claude-opus-5-5",
    "claude-opus-5",
    "claude-sonnet-5-6",
    "claude-sonnet-5-5",
    "claude-fable-5-2",
    "claude-fable-5-1",
];

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    Claude,
    OpenAi,
    Gemini,
    DeepSeek,
    OpenRouter,
    Custom,
}

impl Provider {
    fn address(self) -> Option<&'static str> {
        match self {
            Self::Claude => Some("https://api.anthropic.com/v1"),
            Self::OpenAi => Some("https://api.openai.com/v1"),
            Self::Gemini => Some("https://generativelanguage.googleapis.com/v1beta/openai"),
            Self::DeepSeek => Some("https://api.deepseek.com/v1"),
            Self::OpenRouter => Some("https://openrouter.ai/api/v1"),
            Self::Custom => None,
        }
    }
}

/// The key is kept together with its address, so that it never goes to another service. Without `Debug`, so that it
/// never ends up in a log.
#[derive(Clone, Serialize, Deserialize)]
pub struct Connection {
    pub provider: Provider,
    pub address: String,
    pub model: String,
    pub key: String,
}

impl Connection {
    /// Checks what the user entered. An empty key means the saved one, as long as the address is the same.
    pub fn complete(mut self, saved: Option<Self>) -> Result<Self, String> {
        self.address = self.provider.address().unwrap_or(self.address.trim()).into();
        self.model = self.model.trim().into();
        self.key = self.key.trim().into();
        if !is_safe_address(&self.address) {
            return Err(say!(
                "Alamatnya harus diawali https://. http:// hanya untuk server di komputer atau jaringan rumah Anda",
                "The address must start with https://. http:// is only for servers on your computer or home network"
            ));
        }
        if let Some(saved) = saved.filter(|saved| self.key.is_empty() && saved.address == self.address) {
            self.key = saved.key;
        }
        let is_missing = self.key.is_empty() && self.provider != Provider::Custom;
        if is_missing || !self.key.bytes().all(|byte| byte.is_ascii_graphic()) {
            return Err(say!("Kunci API-nya kosong atau tidak benar", "The API key is empty or not valid"));
        }
        Ok(self)
    }

    pub fn ask(&self, question: &str) -> Result<String, String> {
        let mut body = json!({ "model": self.model, "messages": [{ "role": "user", "content": question }] });
        if self.provider != Provider::Claude {
            return openai_text(&self.send("/chat/completions", Some(&body))?);
        }
        body["max_tokens"] = 16_000.into();
        if self.has_fallback() {
            body["fallbacks"] = "default".into();
        }
        claude_text(&self.send("/messages", Some(&body))?)
    }

    pub fn models(&self) -> Result<Vec<String>, String> {
        let path = if self.provider == Provider::Claude { "/models?limit=1000" } else { "/models" };
        let answer = self.send(path, None)?;
        let ids = answer["data"].as_array().ok_or_else(unusable)?.iter().filter_map(|model| model["id"].as_str());
        let mut names: Vec<String> = ids.map(|id| id.trim_start_matches("models/").into()).collect();
        names.sort();
        Ok(names)
    }

    fn has_fallback(&self) -> bool {
        self.provider == Provider::Claude && WITH_FALLBACK.contains(&self.model.as_str())
    }

    fn send(&self, path: &str, body: Option<&Value>) -> Result<Value, String> {
        let (status, text) = self.exchange(path, body).map_err(|error| match error {
            Error::Timeout(_) => {
                say!("AI tidak menjawab tepat waktu. Coba lagi", "The AI did not answer in time. Try again")
            }
            _ => say!(
                "AI tidak bisa dihubungi. Periksa internet dan alamatnya, lalu coba lagi",
                "The AI cannot be reached. Check your internet and the address, then try again"
            ),
        })?;
        match status {
            200..=299 => serde_json::from_str(&text).map_err(|_| unusable()),
            _ => Err(explain(status, &text)),
        }
    }

    fn exchange(&self, path: &str, body: Option<&Value>) -> Result<(u16, String), Error> {
        let mut request = Request::builder().uri(format!("{}{path}", self.address.trim_end_matches('/')));
        if self.provider == Provider::Claude {
            request = request.header("x-api-key", &self.key).header("anthropic-version", "2026-10-21");
            if body.is_some() && self.has_fallback() {
                request = request.header("anthropic-beta", "server-side-fallback-2026-07-01");
            }
        } else if !self.key.is_empty() {
            request = request.header("Authorization", format!("Bearer {}", self.key));
        }
        // A redirect must never carry the key to another address.
        let agent = http::agent(CONNECT_TIME, ANSWER_TIME, 0);
        let mut answer = match body {
            Some(body) => {
                let request = request.method("POST").header("Content-Type", "application/json");
                agent.run(request.body(body.to_string())?)?
            }
            None => agent.run(request.body(())?)?,
        };
        let mut text = Vec::new();
        answer.body_mut().as_reader().take(ANSWER_SIZE).read_to_end(&mut text)?;
        Ok((answer.status().as_u16(), String::from_utf8_lossy(&text).into_owned()))
    }
}

/// Plain http would show the key to everyone on the way.
fn is_safe_address(address: &str) -> bool {
    let Ok(uri) = address.parse::<Uri>() else { return false };
    let host = uri.host().unwrap_or_default().to_lowercase();
    let is_home = || match host.parse::<Ipv4Addr>() {
        Ok(ip) => ip.is_loopback() || ip.is_private(),
        Err(_) => host == "localhost" || host == "[::1]" || host.ends_with(".local"),
    };
    uri.query().is_none()
        && match uri.scheme_str() {
            Some("https") => !host.is_empty(),
            Some("http") => is_home(),
            _ => false,
        }
}

fn claude_text(answer: &Value) -> Result<String, String> {
    if answer["stop_reason"] == "refusal" {
        return Err(declined());
    }
    let blocks = answer["content"].as_array().ok_or_else(unusable)?;
    Ok(blocks.iter().filter(|block| block["type"] == "text").filter_map(|block| block["text"].as_str()).collect())
}

fn openai_text(answer: &Value) -> Result<String, String> {
    let choice = &answer["choices"][0];
    let message = &choice["message"];
    if choice["finish_reason"] == "content_filter" || message["refusal"].is_string() {
        return Err(declined());
    }
    message["content"].as_str().map(Into::into).ok_or_else(unusable)
}

fn declined() -> String {
    say!(
        "AI menolak permintaan ini. Jelaskan dengan cara lain",
        "The AI declined this request. Describe it differently"
    )
}

fn unusable() -> String {
    say!(
        "AI tidak bisa menjawab. Coba lagi nanti, atau pilih model lain",
        "The AI could not answer. Try again later, or choose another model"
    )
}

/// The services share most status codes, but tell some causes apart only in the text.
fn explain(status: u16, text: &str) -> String {
    let text = text.to_lowercase();
    let is_unpaid = status == 402 || text.contains("credit balance") || text.contains("insufficient_quota");
    match status {
        _ if is_unpaid => say!("Kredit akun AI Anda habis", "Your account with this AI has no credit left"),
        401 | 403 => wrong_key(),
        400 if text.contains("api key") => wrong_key(),
        300..=399 | 404 => say!(
            "Model atau alamat AI ini tidak ada. Pilih yang lain di Pengaturan",
            "This model or address does not exist. Choose another one in Settings"
        ),
        429 | 500.. => say!(
            "AI sedang sibuk, atau batas Anda tercapai. Coba lagi nanti",
            "The AI is busy, or your limit is reached. Try again later"
        ),
        _ => unusable(),
    }
}

fn wrong_key() -> String {
    say!("Kunci API-nya ditolak. Periksa di Pengaturan", "The API key was refused. Check it in Settings")
}

#[cfg(test)]
mod tests;
