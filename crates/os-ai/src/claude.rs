// Copyright (C) 2026 ItsAlphaNeon
// Copyright (C) 2026 overclocker972
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Claude, through the Messages API (raw HTTPS: there is no official Rust SDK). Structured outputs hold the answer to
//! [`crate::schema`]; adaptive thinking lets the model plan the harmony and the groove before writing.

use std::time::Duration;

use serde_json::{Value, json};

use crate::ask::Question;
use crate::{Generated, MusicAiProvider, Request};

pub const URL: &str = "https://api.anthropic.com/v1/messages";
/// The models offered in the app, best first.
pub const MODELS: [&str; 3] = ["claude-opus-5-5", "claude-sonnet-5-5", "claude-haiku-5-5"];
pub const DEFAULT_MODEL: &str = MODELS[0];

pub struct ClaudeProvider {
    model: String,
    key: String,
}

impl ClaudeProvider {
    /// `key` comes from [`crate::keychain::load`], never from the code or a file.
    pub fn new(model: &str, key: String) -> ClaudeProvider {
        let model = if model.trim().is_empty() { DEFAULT_MODEL } else { model.trim() };
        ClaudeProvider { model: model.to_string(), key }
    }

    /// The request body (no sampling parameters: the current models refuse them).
    pub fn body(&self, req: &Request) -> Value {
        json!({
            "model": self.model,
            "max_tokens": 16000,
            "thinking": { "type": "adaptive" },
            "system": crate::system_prompt(),
            "messages": [{ "role": "user", "content": crate::user_prompt(req) }],
            "output_config": { "format": { "type": "json_schema", "schema": crate::schema() } }
        })
    }

    /// The body of a question ([`crate::ask`]): plain text, a shorter answer.
    pub fn ask_body(&self, q: &Question) -> Value {
        json!({
            "model": self.model,
            "max_tokens": 4000,
            "thinking": { "type": "adaptive" },
            "system": crate::ask::system(),
            "messages": [{ "role": "user", "content": crate::ask::prompt(q, None) }]
        })
    }

    fn post(&self, body: &Value) -> Result<String, String> {
        let agent = crate::net::agent(Duration::from_secs(600))?;
        let headers = [("x-api-key", self.key.as_str()), ("anthropic-version", "2023-06-01")];
        let (status, body) = crate::net::post_json(&agent, URL, &headers, body)?;
        answer(status, &body)
    }
}

impl MusicAiProvider for ClaudeProvider {
    fn name(&self) -> &str {
        "Claude"
    }

    fn generate(&self, req: &Request) -> Result<Generated, String> {
        let text = self.post(&self.body(req))?;
        crate::parse(&text, req)
    }

    fn ask(&self, q: &Question) -> Result<String, String> {
        self.post(&self.ask_body(q)).map(|t| t.trim().to_string())
    }
}

/// The text of a Messages API answer, or why there is none.
pub fn answer(status: u16, body: &[u8]) -> Result<String, String> {
    let v: Value = serde_json::from_slice(body).map_err(|_| format!("réponse illisible de l'API (HTTP {status})"))?;
    if status != 200 {
        let message = v["error"]["message"].as_str().unwrap_or("erreur inconnue");
        return Err(match status {
            401 => "clé API refusée : vérifiez-la dans le panneau de l'assistant".into(),
            403 => format!("accès refusé : {message}"),
            404 => format!("modèle introuvable : {message}"),
            429 => "trop de requêtes ou quota atteint : réessayez dans un moment".into(),
            529 => "l'API est surchargée : réessayez dans un moment".into(),
            _ => format!("HTTP {status} : {message}"),
        });
    }
    match v["stop_reason"].as_str() {
        Some("refusal") => return Err("le modèle a refusé cette demande".into()),
        Some("max_tokens") => return Err("réponse coupée (trop longue) : demandez moins de mesures".into()),
        _ => {}
    }
    let text: String = v["content"]
        .as_array()
        .map(|blocks| blocks.iter().filter(|b| b["type"] == "text").filter_map(|b| b["text"].as_str()).collect())
        .unwrap_or_default();
    if text.trim().is_empty() {
        return Err("réponse vide".into());
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Mode;

    #[test]
    fn body_has_no_sampling_parameters_and_a_strict_format() {
        let p = ClaudeProvider::new("", "k".into());
        let r = Request { mode: Mode::Drums, prompt: "boom bap".into(), bars: 1, tempo: 90.0, context: Vec::new() };
        let b = p.body(&r);
        assert_eq!(b["model"], DEFAULT_MODEL);
        assert_eq!(b["thinking"]["type"], "adaptive");
        assert!(b.get("temperature").is_none() && b.get("top_p").is_none() && b.get("top_k").is_none());
        assert_eq!(b["output_config"]["format"]["type"], "json_schema");
        assert_eq!(b["messages"].as_array().unwrap().len(), 1, "no assistant prefill");
        assert!(!b.to_string().contains("\"k\""), "the key never goes in the body");
    }

    #[test]
    fn a_question_asks_for_words() {
        let p = ClaudeProvider::new("", "k".into());
        let b = p.ask_body(&crate::ask::Question { topic: crate::ask::Topic::Analyze, text: String::new(), facts: "Tempo : 120".into() });
        assert!(b.get("output_config").is_none(), "a plain answer: no schema");
        assert!(b["messages"][0]["content"].as_str().unwrap().contains("Tempo : 120"));
        assert!(!b.to_string().contains("\"k\""));
    }

    #[test]
    fn reads_text_blocks_only() {
        let body = br#"{"content":[{"type":"thinking","thinking":"{not this}"},{"type":"text","text":"{\"a\":1}"}],"stop_reason":"end_turn"}"#;
        assert_eq!(answer(200, body).unwrap(), "{\"a\":1}");
    }

    #[test]
    fn explains_failures() {
        assert!(answer(401, br#"{"type":"error","error":{"type":"authentication_error","message":"bad"}}"#).unwrap_err().contains("clé API"));
        assert!(answer(200, br#"{"content":[],"stop_reason":"refusal"}"#).unwrap_err().contains("refusé"));
        assert!(answer(200, br#"{"content":[{"type":"text","text":"{"}],"stop_reason":"max_tokens"}"#).unwrap_err().contains("coupée"));
        assert!(answer(500, b"<html>").is_err());
    }
}
