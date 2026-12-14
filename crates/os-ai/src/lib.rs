// Copyright (C) 2026 ItsAlphaNeon
// Copyright (C) 2026 overclocker972
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! The music assistant (GreenLemonStudio). A language model writes *symbolic* MIDI, never audio: a JSON document of
//! tracks (a role such as kick or chords, and notes in 16th-note steps) that the app previews and then inserts into a
//! new pattern. Every provider sits behind [`MusicAiProvider`]; three are built in: [`apple::AppleProvider`] (Apple's
//! on-device model, free and offline, macOS 26 or later), [`claude::ClaudeProvider`] (the key in the macOS Keychain:
//! [`keychain`]) and [`ollama::OllamaProvider`] (a local model).
//!
//! A call blocks for seconds to minutes: the app makes it on a thread of its own, never on the UI or audio thread.
//! Whatever comes back is checked and clamped by [`parse`] (keys 0-127, velocities 1-127, notes inside the bars asked
//! for), so a model's mistake cannot reach the project as anything but a few dropped notes.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub mod apple;
pub mod ask;
pub mod claude;
pub mod intent;
pub mod keychain;
mod net;
pub mod ollama;

/// What the assistant is asked for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Drums,
    Melody,
    Chords,
    Bass,
    Beat,
    Variation,
    Continue,
    Harmonize,
    Humanize,
}

impl Mode {
    pub const ALL: [Mode; 9] =
        [Mode::Drums, Mode::Melody, Mode::Chords, Mode::Bass, Mode::Beat, Mode::Variation, Mode::Continue, Mode::Harmonize, Mode::Humanize];

    /// The label shown in the app (French, as the rest of GreenLemonStudio's additions).
    pub fn label(self) -> &'static str {
        match self {
            Mode::Drums => "Batterie",
            Mode::Melody => "Mélodie",
            Mode::Chords => "Accords",
            Mode::Bass => "Basse / 808",
            Mode::Beat => "Beat complet",
            Mode::Variation => "Variation",
            Mode::Continue => "Continuer",
            Mode::Harmonize => "Harmoniser",
            Mode::Humanize => "Humaniser",
        }
    }

    /// Works on the notes already in the current pattern (sent along as context).
    pub fn needs_context(self) -> bool {
        matches!(self, Mode::Variation | Mode::Continue | Mode::Harmonize | Mode::Humanize)
    }

    fn brief(self) -> &'static str {
        match self {
            Mode::Drums => "Write a drum pattern. Use only the roles kick, snare, hat, clap and perc. Keep every drum at key 60 with length 1; put the kick on beats 1 and 3 (or syncopate for trap), the snare or clap on beats 2 and 4, hats on 8th or 16th notes, and velocities between 80 and 120 with accents on the strong beats.",
            Mode::Melody => "Write a melody. Use one track with the role melody (or lead for a sharper, brighter line). Keep all notes in one key, mostly stepwise motion with a few leaps, phrase endings on chord tones (1, 3 or 5), varied durations, and velocities between 70 and 100; leave some rests so it breathes.",
            Mode::Chords => "Write a chord progression. Use one track with the role chords; stack the chord tones as notes that start together (length 4 to 16 steps), one chord per bar or every two bars, all in the same key, with velocities between 60 and 85.",
            Mode::Bass => "Write a bass line. Use one track with the role bass, or 808 for a long, gliding trap-style sub bass. Stay low (keys 28-48), follow the chord roots, lock to the kick, with velocities between 85 and 110.",
            Mode::Beat => "Write a complete beat: drums (kick, snare or clap, hat, optionally perc), a bass or 808, chords and a melody, all in the same key, with the parts locking together (bass to kick, melody to chords).",
            Mode::Variation => "Write a variation of the context pattern: keep its roles, key and feel, change rhythm and notes enough to be fresh but recognisable. Keep the same length and tempo.",
            Mode::Continue => "Write what comes next after the context pattern: the following bars, same roles, key and style, moving the idea forward. Keep the same length as asked.",
            Mode::Harmonize => "Harmonise the context pattern: return the context tracks unchanged plus new tracks (chords, or a second melody line with the role lead) that fit them. Do not alter the existing notes.",
            Mode::Humanize => "Humanise the context pattern: return the same tracks and notes, with small timing offsets (fractions of a step, mostly within ±0.15) and varied velocities, as a human player would. Do not add or remove notes.",
        }
    }
}

/// What a track plays; the app maps each role to a channel of the same name (or adds one).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Role {
    #[serde(rename = "kick")]
    Kick,
    #[serde(rename = "snare")]
    Snare,
    #[serde(rename = "hat")]
    Hat,
    #[serde(rename = "clap")]
    Clap,
    #[serde(rename = "perc")]
    Perc,
    #[serde(rename = "bass")]
    Bass,
    #[serde(rename = "808")]
    Sub808,
    #[serde(rename = "chords")]
    Chords,
    #[serde(rename = "melody")]
    Melody,
    #[serde(rename = "lead")]
    Lead,
}

impl Role {
    pub const ALL: [Role; 10] =
        [Role::Kick, Role::Snare, Role::Hat, Role::Clap, Role::Perc, Role::Bass, Role::Sub808, Role::Chords, Role::Melody, Role::Lead];

    /// The JSON name.
    pub fn id(self) -> &'static str {
        match self {
            Role::Kick => "kick",
            Role::Snare => "snare",
            Role::Hat => "hat",
            Role::Clap => "clap",
            Role::Perc => "perc",
            Role::Bass => "bass",
            Role::Sub808 => "808",
            Role::Chords => "chords",
            Role::Melody => "melody",
            Role::Lead => "lead",
        }
    }

    /// The channel name the app uses for it.
    pub fn channel_name(self) -> &'static str {
        match self {
            Role::Kick => "Kick",
            Role::Snare => "Snare",
            Role::Hat => "Hat",
            Role::Clap => "Clap",
            Role::Perc => "Perc",
            Role::Bass => "Bass",
            Role::Sub808 => "808",
            Role::Chords => "Chords",
            Role::Melody => "Melody",
            Role::Lead => "Lead",
        }
    }

    /// A one-shot drum: played at one key (60, the sample's own pitch).
    pub fn is_drum(self) -> bool {
        matches!(self, Role::Kick | Role::Snare | Role::Hat | Role::Clap | Role::Perc)
    }

    /// The role a JSON name or a channel name stands for (case ignored; a few common synonyms).
    pub fn from_name(name: &str) -> Option<Role> {
        let n = name.trim().to_ascii_lowercase();
        let n = n.as_str();
        Some(match n {
            "kick" | "bd" | "kick drum" | "bass drum" => Role::Kick,
            "snare" | "sd" | "snare drum" | "rim" => Role::Snare,
            "hat" | "hats" | "hihat" | "hi-hat" | "hi hat" | "hh" | "open hat" | "closed hat" => Role::Hat,
            "clap" | "claps" => Role::Clap,
            "perc" | "percussion" | "shaker" | "tom" | "toms" => Role::Perc,
            "bass" | "bassline" | "bass line" => Role::Bass,
            "808" | "sub" | "sub bass" | "808 bass" => Role::Sub808,
            "chords" | "chord" | "pad" | "keys" | "piano" => Role::Chords,
            "melody" | "mel" => Role::Melody,
            "lead" | "counter melody" | "countermelody" | "harmony" => Role::Lead,
            _ => return None,
        })
    }
}

/// A note, in 16th-note steps from the pattern's start (16 steps make a 4/4 bar). `start` may carry a fraction (a
/// humanised or swung note); `key` is a MIDI key (60 = middle C, C5 in the app's naming).
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Note {
    pub start: f32,
    pub length: f32,
    pub key: u8,
    pub velocity: u8,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Track {
    pub role: Role,
    pub notes: Vec<Note>,
}

/// What a provider returns, checked: every note inside `bars`, every value in range.
#[derive(Clone, PartialEq, Debug)]
pub struct Generated {
    pub name: String,
    pub tracks: Vec<Track>,
}

impl Generated {
    pub fn note_count(&self) -> usize {
        self.tracks.iter().map(|t| t.notes.len()).sum()
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Request {
    pub mode: Mode,
    /// The user's own words (style, key, mood…); may be empty.
    pub prompt: String,
    /// The pattern's length, 1 to [`MAX_BARS`].
    pub bars: u8,
    pub tempo: f32,
    /// The current pattern's notes, for the modes that work on them ([`Mode::needs_context`]).
    pub context: Vec<Track>,
}

impl Request {
    /// What the user's words ask for: key, mood, tempo, parts, sound ([`intent::read`]).
    pub fn wants(&self) -> intent::Intent {
        intent::read(&self.prompt)
    }

    /// A melody or a bass line asked for with its chords ("une mélodie avec des accords").
    pub fn with_chords(&self) -> bool {
        matches!(self.mode, Mode::Melody | Mode::Bass) && self.wants().with_chords
    }
}

/// The hard requirements read from the user's words (a named key, or the scale a mood implies), one line each.
pub(crate) fn requirements(req: &Request) -> String {
    let w = req.wants();
    let mut s = String::new();
    if let Some(k) = w.key {
        s.push_str(&format!("Key: {} (required: every tonal part in this key).\n", k.english()));
    } else if let Some(minor) = w.minor {
        s.push_str(&format!("Scale: {} (required).\n", if minor { "minor" } else { "major" }));
    }
    s
}

pub const MAX_BARS: u8 = 16;
/// More notes than this in a track are dropped (a model looping on itself).
pub const MAX_NOTES_PER_TRACK: usize = 1024;

/// A source of generated patterns. `generate` blocks (a network call): call it from a thread of its own.
pub trait MusicAiProvider: Send {
    /// For messages: "Claude", "Ollama".
    fn name(&self) -> &str;
    fn generate(&self, req: &Request) -> Result<Generated, String>;
    /// An answer in words ([`ask`]): an analysis of the project or how to do something, resting on the facts given.
    fn ask(&self, q: &ask::Question) -> Result<String, String>;
}

/// The JSON schema every answer must follow (also given to the models that can enforce it).
pub fn schema() -> Value {
    let roles: Vec<&str> = Role::ALL.iter().map(|r| r.id()).collect();
    json!({
        "type": "object",
        "properties": {
            "name": { "type": "string", "description": "A short name for the pattern" },
            "tracks": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "role": { "type": "string", "enum": roles },
                        "notes": {
                            "type": "array",
                            "items": {
                                "type": "object",
                                "properties": {
                                    "start": { "type": "number", "description": "In 16th-note steps from the pattern start" },
                                    "length": { "type": "number", "description": "In 16th-note steps" },
                                    "key": { "type": "integer", "description": "MIDI key, 0-127, 60 = middle C" },
                                    "velocity": { "type": "integer", "description": "1-127" }
                                },
                                "required": ["start", "length", "key", "velocity"],
                                "additionalProperties": false
                            }
                        }
                    },
                    "required": ["role", "notes"],
                    "additionalProperties": false
                }
            }
        },
        "required": ["name", "tracks"],
        "additionalProperties": false
    })
}

/// The standing instructions: the format and the musical conventions.
pub fn system_prompt() -> String {
    let roles: Vec<&str> = Role::ALL.iter().map(|r| r.id()).collect();
    format!(
        "You are the music assistant of GreenLemonStudio, a pattern-based music production app. You write symbolic MIDI \
         as JSON, never prose.\n\n\
         Format: one JSON object {{\"name\": string, \"tracks\": [{{\"role\": string, \"notes\": [{{\"start\", \"length\", \
         \"key\", \"velocity\"}}]}}]}}.\n\
         - Time is counted in 16th-note steps from the start of the pattern: 4 steps per beat, 16 steps per 4/4 bar. \
         start and length may have fractions (0.5 = a 32nd note).\n\
         - Every note must start before the end of the pattern (bars × 16 steps).\n\
         - key is a MIDI key number, 60 = middle C. velocity is 1-127.\n\
         - role is one of: {}. Use each role at most once.\n\
         - Drum roles (kick, snare, hat, clap, perc) are one-shot samples: always key 60, length 1.\n\
         - bass and 808 stay low (keys 28-52); chords sit around 48-72; melody and lead around 60-84.\n\
         - Write idiomatic, musical parts for the requested style: real grooves, coherent harmony, one key for all \
         tonal parts, varied velocities.\n\
         - Musical rules: keep every tonal part in the same key; use scale degrees, not random notes; let the bass \
         follow the chord roots and lock to the kick; let the melody land on chord tones on strong beats; avoid \
         parallel octaves and clashing dissonances unless the style asks for them; keep velocities varied (never all \
         the same) and drums accented on the strong beats.\n\
         - Before answering, check: every note starts before the end of the pattern, all keys are in range, every \
         track has at least one note, drum notes are one-shot (key 60, length 1), and the JSON is valid.\n\
         - Answer with the JSON object only.",
        roles.join(", ")
    )
}

/// The request itself.
pub fn user_prompt(req: &Request) -> String {
    let bars = req.bars.clamp(1, MAX_BARS);
    let mut s = format!(
        "Task: {}\nLength: {bars} bar{} of 4/4 ({} steps). Tempo: {:.0} BPM.\n",
        req.mode.brief(),
        if bars == 1 { "" } else { "s" },
        u32::from(bars) * 16,
        req.tempo
    );
    if req.with_chords() {
        s.push_str(&format!(
            "Also add a track with the role chords: the progression the {} follows.\n",
            if req.mode == Mode::Melody { "melody" } else { "bass" }
        ));
    }
    s.push_str(&requirements(req));
    let words = req.prompt.trim();
    if words.is_empty() {
        s.push_str("Style: your choice, something that sounds good at this tempo.\n");
    } else {
        s.push_str(&format!("Style and wishes from the user: {words}\n"));
    }
    if req.mode.needs_context() {
        let context = json!({ "tracks": req.context });
        s.push_str(&format!("Context pattern (the notes now in the user's pattern):\n{context}\n"));
    }
    s
}

#[derive(Deserialize)]
struct WireGenerated {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    tracks: Vec<WireTrack>,
}

#[derive(Deserialize)]
struct WireTrack {
    #[serde(default)]
    role: String,
    #[serde(default)]
    notes: Vec<WireNote>,
}

#[derive(Deserialize)]
struct WireNote {
    start: f64,
    length: f64,
    key: f64,
    #[serde(default = "default_velocity")]
    velocity: f64,
}

fn default_velocity() -> f64 {
    100.0
}

/// Reads a model's answer: the JSON object in `text` (any prose around it ignored), checked and clamped to `req`.
/// Tracks of an unknown role are dropped, two tracks of one role merged; an answer without a single note is an error.
pub fn parse(text: &str, req: &Request) -> Result<Generated, String> {
    let (Some(a), Some(b)) = (text.find('{'), text.rfind('}')) else {
        return Err("la réponse ne contient pas de JSON".into());
    };
    if b < a {
        return Err("la réponse ne contient pas de JSON".into());
    }
    let wire: WireGenerated = serde_json::from_str(&text[a..=b]).map_err(|e| format!("JSON invalide : {e}"))?;
    let steps = f64::from(req.bars.clamp(1, MAX_BARS)) * 16.0;
    let mut tracks: Vec<Track> = Vec::new();
    for t in wire.tracks {
        let Some(role) = Role::from_name(&t.role) else { continue };
        let mut notes: Vec<Note> = t
            .notes
            .iter()
            .filter(|n| n.start.is_finite() && n.length.is_finite() && n.key.is_finite() && n.velocity.is_finite())
            .filter(|n| n.start > -0.5 && n.start < steps)
            .map(|n| {
                let start = n.start.max(0.0);
                let length = if role.is_drum() { n.length.clamp(0.25, 1.0) } else { n.length.clamp(0.25, steps - start) };
                let key = if role.is_drum() { 60 } else { n.key.round().clamp(0.0, 127.0) as u8 };
                Note { start: start as f32, length: length.max(0.25) as f32, key, velocity: n.velocity.round().clamp(1.0, 127.0) as u8 }
            })
            .take(MAX_NOTES_PER_TRACK)
            .collect();
        notes.sort_by(|a, b| a.start.total_cmp(&b.start).then(a.key.cmp(&b.key)));
        notes.dedup_by(|a, b| a.key == b.key && (a.start - b.start).abs() < 0.01);
        match tracks.iter_mut().find(|x| x.role == role) {
            Some(x) => {
                x.notes.extend(notes);
                x.notes.sort_by(|a, b| a.start.total_cmp(&b.start).then(a.key.cmp(&b.key)));
                x.notes.truncate(MAX_NOTES_PER_TRACK);
            }
            None => tracks.push(Track { role, notes }),
        }
    }
    tracks.retain(|t| !t.notes.is_empty());
    if tracks.is_empty() {
        return Err("la réponse ne contient aucune note utilisable".into());
    }
    let name = wire.name.map(|n| n.trim().chars().take(48).collect::<String>()).filter(|n| !n.is_empty());
    Ok(Generated { name: name.unwrap_or_else(|| req.mode.label().to_string()), tracks })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(mode: Mode, bars: u8) -> Request {
        Request { mode, prompt: String::new(), bars, tempo: 140.0, context: Vec::new() }
    }

    #[test]
    fn the_prompt_carries_the_users_key_and_parts() {
        let mut r = req(Mode::Melody, 4);
        r.prompt = "Crée-moi une mélodie mélancolique à 120 BPM avec des accords de piano".into();
        let p = user_prompt(&r);
        assert!(p.contains("Scale: minor (required)"), "{p}");
        assert!(p.contains("role chords"), "{p}");
        r.prompt = "une basse en fa dièse mineur".into();
        r.mode = Mode::Bass;
        let p = user_prompt(&r);
        assert!(p.contains("Key: F# minor (required"), "{p}");
        assert!(!p.contains("role chords"), "{p}");
    }

    #[test]
    fn parses_and_clamps() {
        let text = r#"Here you go: {"name":"Trap","tracks":[
            {"role":"kick","notes":[{"start":0,"length":4,"key":36,"velocity":200},{"start":40,"length":1,"key":36,"velocity":90}]},
            {"role":"808","notes":[{"start":0,"length":99,"key":200.4,"velocity":0}]},
            {"role":"cowbell","notes":[{"start":0,"length":1,"key":60,"velocity":90}]},
            {"role":"Hi-Hat","notes":[{"start":2.5,"length":1,"key":42,"velocity":70.6}]}
        ]} done"#;
        let g = parse(text, &req(Mode::Beat, 2)).unwrap();
        assert_eq!(g.name, "Trap");
        assert_eq!(g.tracks.len(), 3, "the unknown role is dropped");
        let kick = &g.tracks[0];
        assert_eq!(kick.role, Role::Kick);
        assert_eq!(kick.notes.len(), 1, "a note past 2 bars (32 steps) is dropped");
        assert_eq!(kick.notes[0], Note { start: 0.0, length: 1.0, key: 60, velocity: 127 });
        let sub = &g.tracks[1];
        assert_eq!(sub.notes[0], Note { start: 0.0, length: 32.0, key: 127, velocity: 1 });
        assert_eq!(g.tracks[2].role, Role::Hat);
        assert_eq!(g.tracks[2].notes[0].start, 2.5);
        assert_eq!(g.tracks[2].notes[0].velocity, 71);
        assert_eq!(g.note_count(), 3);
    }

    #[test]
    fn merges_a_role_given_twice_and_drops_duplicates() {
        let text = r#"{"name":"x","tracks":[
            {"role":"chords","notes":[{"start":0,"length":4,"key":60,"velocity":90},{"start":0,"length":4,"key":60,"velocity":80}]},
            {"role":"chords","notes":[{"start":0,"length":4,"key":64,"velocity":90}]}]}"#;
        let g = parse(text, &req(Mode::Chords, 1)).unwrap();
        assert_eq!(g.tracks.len(), 1);
        assert_eq!(g.tracks[0].notes.iter().map(|n| n.key).collect::<Vec<_>>(), [60, 64]);
    }

    #[test]
    fn rejects_empty_and_garbage() {
        assert!(parse("no json here", &req(Mode::Drums, 1)).is_err());
        assert!(parse(r#"{"name":"x","tracks":[]}"#, &req(Mode::Drums, 1)).is_err());
        assert!(parse(r#"{"name":"x","tracks":[{"role":"kick","notes":[{"start":99,"length":1,"key":60,"velocity":9}]}]}"#, &req(Mode::Drums, 1)).is_err());
        assert!(parse("} {", &req(Mode::Drums, 1)).is_err());
    }

    #[test]
    fn falls_back_to_the_mode_label_for_a_name() {
        let g = parse(r#"{"tracks":[{"role":"melody","notes":[{"start":0,"length":2,"key":72,"velocity":100}]}]}"#, &req(Mode::Melody, 1)).unwrap();
        assert_eq!(g.name, "Mélodie");
    }

    #[test]
    fn schema_is_strict_and_lists_every_role() {
        let s = schema();
        assert_eq!(s["additionalProperties"], false);
        let track = &s["properties"]["tracks"]["items"];
        assert_eq!(track["additionalProperties"], false);
        assert_eq!(track["properties"]["notes"]["items"]["additionalProperties"], false);
        assert_eq!(track["properties"]["role"]["enum"].as_array().unwrap().len(), Role::ALL.len());
    }

    #[test]
    fn prompts_carry_the_request() {
        let mut r = req(Mode::Humanize, 4);
        r.prompt = "lo-fi, Ré mineur".into();
        r.context = vec![Track { role: Role::Kick, notes: vec![Note { start: 0.0, length: 1.0, key: 60, velocity: 100 }] }];
        let p = user_prompt(&r);
        assert!(p.contains("64 steps") && p.contains("lo-fi, Ré mineur") && p.contains("\"kick\""));
        assert!(!user_prompt(&req(Mode::Drums, 1)).contains("Context"));
        assert!(system_prompt().contains("808"));
    }

    #[test]
    fn role_names() {
        for r in Role::ALL {
            assert_eq!(Role::from_name(r.id()), Some(r));
            assert_eq!(Role::from_name(r.channel_name()), Some(r));
        }
        assert_eq!(Role::from_name(" HiHat "), Some(Role::Hat));
        assert_eq!(Role::from_name("Sampler"), None);
    }
}
