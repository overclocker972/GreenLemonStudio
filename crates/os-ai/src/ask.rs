// Copyright (C) 2026 overclocker972
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Answers in words, not notes: an analysis of the open project, or how to do something in the app. The app gathers
//! the facts itself (what the project holds, the guide entries the question matches) and the model only puts them into
//! words, so it cannot describe a feature the app does not have or a track the project does not hold.

/// What the user asks about.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Topic {
    /// « Analyse mon projet » : what is there, what is missing, what to try next.
    Analyze,
    /// « Comment je fais un sidechain ? » : how to do something in GreenLemonStudio.
    Howto,
}

/// A question, with the facts the answer must rest on.
#[derive(Clone, Debug)]
pub struct Question {
    pub topic: Topic,
    /// The user's words (may be empty for an analysis).
    pub text: String,
    /// What the app knows: the project's summary, or the guide entries the question matches. One fact a line.
    pub facts: String,
}

/// The system prompt: French, short, only the facts given.
pub fn system() -> String {
    "Tu es l'assistant de GreenLemonStudio, une station de travail audio (DAW) pour macOS. Tu réponds en français, \
     simplement, en 180 mots au plus, avec des listes courtes quand c'est utile. Tu t'appuies uniquement sur les faits \
     fournis entre les balises <faits> : n'invente jamais une fonction, un menu, un raccourci, un plugin ou une piste \
     qui n'y figure pas. Si les faits ne permettent pas de répondre, dis-le franchement et propose la piste la plus \
     proche parmi les faits. Pas de Markdown lourd : ni titres, ni tableaux, ni gras."
        .into()
}

/// The user turn: the facts, then the request. `max_facts` cuts the facts (on a line boundary) for models with a small
/// context.
pub fn prompt(q: &Question, max_facts: Option<usize>) -> String {
    let facts = match max_facts {
        Some(max) => cut(&q.facts, max),
        None => q.facts.trim().to_string(),
    };
    let ask = match q.topic {
        Topic::Analyze => {
            let focus = q.text.trim();
            let focus = if focus.is_empty() { String::new() } else { format!(" La demande précise : « {focus} ».") };
            format!(
                "Analyse ce projet de musique pour son auteur : ce qui est déjà là, ce qui manque ou pose problème, puis \
                 trois idées concrètes pour avancer, faisables avec les fonctions citées.{focus}"
            )
        }
        Topic::Howto => format!("Question de l'utilisateur : « {} ». Explique pas à pas comment faire.", q.text.trim()),
    };
    format!("<faits>\n{facts}\n</faits>\n\n{ask}")
}

/// `text` cut to at most `max` bytes, at the last whole line that fits (with a marker when anything was dropped).
fn cut(text: &str, max: usize) -> String {
    let text = text.trim();
    if text.len() <= max {
        return text.to_string();
    }
    let mut out = String::new();
    for line in text.lines() {
        if out.len() + line.len() + 1 > max.saturating_sub(4) {
            break;
        }
        out.push_str(line);
        out.push('\n');
    }
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_prompt_carries_the_facts_and_the_question() {
        let q = Question { topic: Topic::Howto, text: " sidechain ? ".into(), facts: "a\nb".into() };
        let p = prompt(&q, None);
        assert!(p.starts_with("<faits>\na\nb\n</faits>"));
        assert!(p.contains("« sidechain ? »"));
        let a = prompt(&Question { topic: Topic::Analyze, text: String::new(), facts: "x".into() }, None);
        assert!(a.contains("trois idées") && !a.contains("précise"));
        assert!(system().contains("n'invente jamais"));
    }

    #[test]
    fn facts_are_cut_on_whole_lines() {
        let facts = (0..100).map(|i| format!("fait numéro {i}")).collect::<Vec<_>>().join("\n");
        let q = Question { topic: Topic::Analyze, text: String::new(), facts };
        let p = prompt(&q, Some(120));
        let inside = p.split("</faits>").next().unwrap();
        assert!(inside.len() < 140);
        assert!(inside.contains("fait numéro 0\n") && inside.contains('…'));
        assert!(!inside.contains("numéro 99"));
    }
}
