// Copyright (C) 2026 ItsAlphaNeon
// Copyright (C) 2026 overclocker972
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! A local model through Ollama (`ollama serve`): nothing leaves the Mac, no key. The schema goes in `format`, which
//! Ollama enforces; the answer is still read leniently, as smaller models wander.

use std::time::Duration;

use serde_json::{Value, json};

use crate::ask::Question;
use crate::{Generated, MusicAiProvider, Request};

pub const DEFAULT_URL: &str = "http://localhost:11434";
pub const DEFAULT_MODEL: &str = "llama3.1";

pub struct OllamaProvider {
    url: String,
    model: String,
}

impl OllamaProvider {
    pub fn new(url: &str, model: &str) -> OllamaProvider {
        let url = if url.trim().is_empty() { DEFAULT_URL } else { url.trim().trim_end_matches('/') };
        let model = if model.trim().is_empty() { DEFAULT_MODEL } else { model.trim() };
        OllamaProvider { url: url.to_string(), model: model.to_string() }
    }

    pub fn body(&self, req: &Request) -> Value {
        json!({
            "model": self.model,
            "stream": false,
            "format": crate::schema(),
            "messages": [
                { "role": "system", "content": crate::system_prompt() },
                { "role": "user", "content": crate::user_prompt(req) }
            ]
        })
    }

    /// The body of a question ([`crate::ask`]): no `format`, the answer is plain text.
    pub fn ask_body(&self, q: &Question) -> Value {
        json!({
            "model": self.model,
            "stream": false,
            "messages": [
                { "role": "system", "content": crate::ask::system() },
                { "role": "user", "content": crate::ask::prompt(q, None) }
            ]
        })
    }

    fn post(&self, body: &Value) -> Result<String, String> {
        let agent = crate::net::agent(Duration::from_secs(600))?;
        let url = format!("{}/api/chat", self.url);
        let (status, body) = crate::net::post_json(&agent, &url, &[], body)
            .map_err(|e| format!("Ollama ne répond pas sur {} (lancez « ollama serve ») : {e}", self.url))?;
        answer(status, &body, &self.model)
    }
}

impl MusicAiProvider for OllamaProvider {
    fn name(&self) -> &str {
        "Ollama"
    }

    fn generate(&self, req: &Request) -> Result<Generated, String> {
        let text = self.post(&self.body(req))?;
        crate::parse(&text, req)
    }

    fn ask(&self, q: &Question) -> Result<String, String> {
        self.post(&self.ask_body(q)).map(|t| t.trim().to_string())
    }
}

pub fn answer(status: u16, body: &[u8], model: &str) -> Result<String, String> {
    let v: Value = serde_json::from_slice(body).map_err(|_| format!("réponse illisible d'Ollama (HTTP {status})"))?;
    if status != 200 {
        let message = v["error"].as_str().unwrap_or("erreur inconnue");
        return Err(if status == 404 { format!("modèle « {model} » absent : lancez « ollama pull {model} »") } else { format!("Ollama, HTTP {status} : {message}") });
    }
    let text = v["message"]["content"].as_str().unwrap_or_default();
    if text.trim().is_empty() {
        return Err("réponse vide d'Ollama".into());
    }
    Ok(text.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Mode;

    #[test]
    fn defaults_and_body() {
        let p = OllamaProvider::new(" http://localhost:11434/ ", "");
        assert_eq!(p.url, DEFAULT_URL);
        let r = Request { mode: Mode::Chords, prompt: String::new(), bars: 4, tempo: 120.0, context: Vec::new() };
        let b = p.body(&r);
        assert_eq!(b["model"], DEFAULT_MODEL);
        assert_eq!(b["stream"], false);
        assert_eq!(b["messages"][0]["role"], "system");
        assert_eq!(b["format"]["type"], "object");
    }

    #[test]
    fn a_question_has_no_format() {
        let b = OllamaProvider::new("", "").ask_body(&crate::ask::Question { topic: crate::ask::Topic::Analyze, text: String::new(), facts: "Tempo : 120".into() });
        assert!(b.get("format").is_none());
        assert_eq!(b["messages"][1]["role"], "user");
    }

    #[test]
    fn reads_the_message() {
        assert_eq!(answer(200, br#"{"message":{"role":"assistant","content":"{}"}}"#, "m").unwrap(), "{}");
        assert!(answer(404, br#"{"error":"model not found"}"#, "qwen").unwrap_err().contains("ollama pull qwen"));
        assert!(answer(200, br#"{"message":{"content":""}}"#, "m").is_err());
    }
}
