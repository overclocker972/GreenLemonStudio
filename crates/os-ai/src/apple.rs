// Copyright (C) 2026 overclocker972
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Apple's on-device model (Apple Intelligence, macOS 26 or later on Apple silicon): free, offline, no key, nothing
//! leaves the Mac. Swift reaches it, not Rust, so a small helper (`swift/glstudio-apple-ai.swift`, built by
//! `build.rs` and shipped next to the app's executable) runs as a child process: the request goes in on stdin, the
//! answer comes back on stdout.
//!
//! The model is small (a 4096-token window) and guesses poorly at raw MIDI numbers, so for the modes that start from
//! nothing it answers with a *sketch*: a key, one chord degree per bar, drum steps, a one-bar melodic motif. The
//! music theory (which keys make the chord, where the bass root is, how the motif follows the chords) is done here,
//! so every note is in key. The modes that rework the user's pattern send the notes and get notes back, as the
//! other providers do; humanising needs no model at all.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde::Deserialize;
use serde_json::{Value, json};

use crate::{Generated, MAX_BARS, Mode, MusicAiProvider, Note, Request, Role, Track};

/// The helper's file name, next to the app's executable.
pub const HELPER: &str = "glstudio-apple-ai";
/// A generation takes 20-40 s on an M-series Mac; past this the helper is stopped.
const TIMEOUT: Duration = Duration::from_secs(240);
/// The context pattern must leave room in the model's 4096 tokens (about 3 characters a token for this JSON).
const MAX_CONTEXT_PROMPT: usize = 6000;
/// The facts of a question ([`crate::ask`]) must leave room for a few hundred words of answer in those 4096 tokens.
const MAX_ASK_FACTS: usize = 3500;

const MINOR: [i32; 7] = [0, 2, 3, 5, 7, 8, 10];
const MAJOR: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];

#[derive(Default)]
pub struct AppleProvider;

impl AppleProvider {
    pub fn new() -> AppleProvider {
        AppleProvider
    }
}

impl MusicAiProvider for AppleProvider {
    fn name(&self) -> &str {
        "Apple Intelligence"
    }

    fn generate(&self, req: &Request) -> Result<Generated, String> {
        match req.mode {
            Mode::Humanize => humanize(req, seed()),
            Mode::Variation | Mode::Continue | Mode::Harmonize => {
                let prompt = crate::user_prompt(req);
                if prompt.len() > MAX_CONTEXT_PROMPT {
                    return Err(too_long());
                }
                let text = run(&json!({ "instructions": crate::system_prompt(), "prompt": prompt, "format": "notes" }))?;
                crate::parse(&text, req)
            }
            _ => {
                let parts = parts(req.mode);
                let text = run(&json!({
                    "instructions": sketch_instructions(&parts),
                    "prompt": sketch_prompt(req),
                    "format": "sketch",
                    "parts": parts,
                }))?;
                let sketch: Sketch = serde_json::from_str(&text).map_err(|e| format!("esquisse illisible de l'IA d'Apple : {e}"))?;
                crate::parse(&expand(&sketch, req).to_string(), req)
            }
        }
    }

    fn ask(&self, q: &crate::ask::Question) -> Result<String, String> {
        let input = json!({
            "instructions": crate::ask::system(),
            "prompt": crate::ask::prompt(q, Some(MAX_ASK_FACTS)),
            "format": "text",
        });
        run(&input).map(|t| t.trim().to_string())
    }
}

/// Where the helper is: next to the executable (the bundle's Contents/MacOS, or target/<profile> under cargo; a
/// test runs from deeper down, target/<profile>/deps or target/<profile>/build/os-ai/<hash>/out).
pub fn helper_path() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    exe.ancestors().skip(1).take(5).map(|dir| dir.join(HELPER)).find(|p| p.is_file())
}

fn missing() -> String {
    "l'assistant Apple (glstudio-apple-ai) est absent : l'IA d'Apple demande macOS 26 ou plus récent sur un Mac Apple \
     silicon ; sinon choisissez Claude ou Ollama"
        .into()
}

fn too_long() -> String {
    "le pattern est trop long pour l'IA d'Apple (elle lit peu de notes à la fois) : raccourcissez-le, ou choisissez Claude"
        .into()
}

/// Runs the helper with `input` on stdin; the model's JSON answer, or a French message.
fn run(input: &Value) -> Result<String, String> {
    let path = helper_path().ok_or_else(missing)?;
    let mut child = Command::new(&path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("impossible de lancer l'assistant Apple : {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(input.to_string().as_bytes()).map_err(|e| format!("assistant Apple : {e}"))?;
    }
    // The helper writes a few kilobytes at most, so waiting before reading cannot fill the pipe.
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if started.elapsed() > TIMEOUT => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("l'IA d'Apple n'a pas répondu à temps".into());
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(100)),
            Err(e) => return Err(format!("assistant Apple : {e}")),
        }
    }
    let output = child.wait_with_output().map_err(|e| format!("assistant Apple : {e}"))?;
    answer(&output.stdout)
}

/// Reads the helper's stdout: `{"json": ...}`, `{"text": ...}` or `{"error": code, "detail": ...}`.
pub fn answer(stdout: &[u8]) -> Result<String, String> {
    let v: Value = serde_json::from_slice(stdout).map_err(|_| "réponse illisible de l'assistant Apple".to_string())?;
    if let Some(text) = v["json"].as_str().or_else(|| v["text"].as_str()) {
        if text.trim().is_empty() {
            return Err("réponse vide de l'IA d'Apple".into());
        }
        return Ok(text.to_string());
    }
    let detail = v["detail"].as_str().unwrap_or_default();
    Err(match v["error"].as_str().unwrap_or_default() {
        "unavailable" if detail.contains("appleIntelligenceNotEnabled") => {
            "Apple Intelligence est désactivée : activez-la dans Réglages Système › Apple Intelligence et Siri".into()
        }
        "unavailable" if detail.contains("deviceNotEligible") => "ce Mac ne prend pas en charge Apple Intelligence : choisissez Claude ou Ollama".into(),
        "unavailable" if detail.contains("modelNotReady") => "le modèle d'Apple se télécharge encore : réessayez dans quelques minutes".into(),
        "unavailable" => format!("l'IA d'Apple n'est pas disponible ({detail})"),
        "generation" if detail.contains("exceededContextWindowSize") => too_long(),
        "generation" if detail.contains("guardrailViolation") => "l'IA d'Apple a refusé la demande : reformulez-la".into(),
        "generation" if detail.contains("unsupportedLanguageOrLocale") => "l'IA d'Apple ne prend pas en charge cette langue : écrivez la demande en français ou en anglais".into(),
        "generation" => format!("l'IA d'Apple a échoué : {}", detail.chars().take(200).collect::<String>()),
        _ => "réponse inattendue de l'assistant Apple".into(),
    })
}

/// The parts of a sketch each mode asks for (the chords also guide the bass and the melody).
fn parts(mode: Mode) -> Vec<&'static str> {
    match mode {
        Mode::Drums => vec!["drums"],
        Mode::Chords => vec!["chords"],
        Mode::Bass => vec!["chords", "bass"],
        Mode::Melody => vec!["chords", "melody"],
        _ => vec!["drums", "chords", "bass", "melody"],
    }
}

/// The parts kept in the result: the chords asked for as a guide are dropped, unless the user asked for them too.
fn kept(req: &Request) -> &'static [&'static str] {
    let with_chords = req.with_chords();
    match req.mode {
        Mode::Drums => &["drums"],
        Mode::Chords => &["chords"],
        Mode::Bass if with_chords => &["chords", "bass"],
        Mode::Bass => &["bass"],
        Mode::Melody if with_chords => &["chords", "melody"],
        Mode::Melody => &["melody"],
        _ => &["drums", "chords", "bass", "melody"],
    }
}

fn sketch_instructions(parts: &[&str]) -> String {
    let mut s = String::from(
        "You are the music assistant of GreenLemonStudio, a music production app. You sketch music; the app turns your \
         sketch into notes.\n\
         - Steps are 16th notes: a 4/4 bar has 16 steps (0-15); beats fall on steps 0, 4, 8 and 12.\n\
         - Choose a tonic and a scale that fit the request (a key named by the user wins: \"do mineur\" = C minor, \
         \"ré\" = D, \"mi\" = E, \"fa\" = F, \"sol\" = G, \"la\" = A, \"si\" = B).\n",
    );
    if parts.contains(&"chords") {
        s.push_str(
            "- chords: one scale degree per bar, a progression typical of the style (minor: 1-6-3-7, 1-4-6-5, 1-6-7-1; \
             major: 1-5-6-4, 1-4-5-1, 6-4-1-5).\n",
        );
    }
    if parts.contains(&"drums") {
        s.push_str(
            "- Drum hits are listed in increasing order and follow the style. Trap: hats on many steps (rolls), snare \
             or clap on 4 and 12, kick sparse and syncopated. Boom bap / hip-hop: kick 0 and 10, snare 4 and 12, hats \
             on even steps. House: kick on 0 4 8 12, clap 4 12, hats on 2 6 10 14.\n",
        );
    }
    if parts.contains(&"bass") {
        s.push_str("- The bass plays the root of each bar's chord on its hits; trap uses an 808, with few, long hits.\n");
    }
    if parts.contains(&"melody") {
        s.push_str(
            "- motif: one bar of melody that the app repeats over the chords. Singable: 3 to 6 notes of varied \
             lengths (2 to 4 steps), mostly neighbouring degrees, ending on 1, 3 or 5, with a rest. Never a run up \
             the scale.\n",
        );
    }
    s.push_str(
        "- Keep the progression and the melody in one key; let the bass follow the chord roots and the melody land \
         on chord tones on strong beats.\n",
    );
    s.push_str("- Fill every field; nothing but the sketch.");
    s
}

fn sketch_prompt(req: &Request) -> String {
    let bars = req.bars.clamp(1, MAX_BARS);
    let task = match req.mode {
        Mode::Drums => "a drum pattern",
        Mode::Chords => "a chord progression",
        Mode::Bass => "a bass line (and the chords it follows)",
        Mode::Melody => "a melody (and the chords under it)",
        _ => "a complete beat (drums, bass or 808, chords, melody)",
    };
    let mut s = format!("Task: {task}.\nLength: {bars} bar{} of 4/4", if bars == 1 { "" } else { "s" });
    if req.mode != Mode::Drums {
        s.push_str(&format!(": give {bars} chord{}", if bars == 1 { "" } else { "s" }));
    }
    s.push_str(&format!(". Tempo: {:.0} BPM.\n", req.tempo));
    s.push_str(&crate::requirements(req));
    let words = req.prompt.trim();
    if words.is_empty() {
        s.push_str("Style: your choice, something that sounds good at this tempo.\n");
    } else {
        s.push_str(&format!("Style and wishes from the user: {words}\n"));
    }
    s
}

#[derive(Deserialize, Default)]
struct Sketch {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    tonic: Option<String>,
    #[serde(default)]
    scale: Option<String>,
    #[serde(default)]
    drums: Vec<DrumPart>,
    #[serde(default)]
    chords: Vec<i64>,
    #[serde(default)]
    bass_role: Option<String>,
    #[serde(default)]
    bass_hits: Vec<i64>,
    #[serde(default)]
    motif: Vec<MotifNote>,
}

#[derive(Deserialize)]
struct DrumPart {
    #[serde(default)]
    role: String,
    #[serde(default)]
    hits: Vec<i64>,
}

#[derive(Deserialize, Clone, Copy)]
struct MotifNote {
    step: i64,
    #[serde(default = "two")]
    length: i64,
    degree: i64,
}

fn two() -> i64 {
    2
}

fn tonic_class(name: &str) -> i32 {
    match name.trim() {
        "C" | "B#" => 0,
        "C#" | "Db" => 1,
        "D" => 2,
        "Eb" | "D#" => 3,
        "E" | "Fb" => 4,
        "F" | "E#" => 5,
        "F#" | "Gb" => 6,
        "G" => 7,
        "Ab" | "G#" => 8,
        "A" => 9,
        "Bb" | "A#" => 10,
        "B" | "Cb" => 11,
        _ => 0,
    }
}

/// Steps 0-15 of one bar, sorted, each once.
fn bar_steps(hits: &[i64]) -> Vec<i64> {
    let mut v: Vec<i64> = hits.iter().copied().filter(|h| (0..16).contains(h)).collect();
    v.sort_unstable();
    v.dedup();
    v
}

/// The key of 0-based scale degree `deg` (any integer: 7 is the tonic an octave up) above `base`.
fn pitch(base: i32, scale: &[i32; 7], deg: i32) -> i32 {
    base + scale[deg.rem_euclid(7) as usize] + 12 * deg.div_euclid(7)
}

fn note(start: i64, length: i64, key: i32, velocity: u8) -> Value {
    json!({ "start": start, "length": length, "key": key, "velocity": velocity })
}

/// Turns a sketch into the notes format [`crate::parse`] reads (which then clamps it, as for any model).
fn expand(sk: &Sketch, req: &Request) -> Value {
    let bars = i64::from(req.bars.clamp(1, MAX_BARS));
    // A key or a mood the user named wins over the model's choice (a small model may drift).
    let wants = req.wants();
    let pc = match wants.key {
        Some(k) => i32::from(k.tonic),
        None => tonic_class(sk.tonic.as_deref().unwrap_or("C")),
    };
    let minor = wants.is_minor().unwrap_or(sk.scale.as_deref() != Some("major"));
    let scale = if minor { &MINOR } else { &MAJOR };
    let kept = kept(req);
    // The chord of each bar, 0-based; a progression shorter than the pattern repeats, a longer one is cut.
    let chords: Vec<i32> = sk.chords.iter().filter(|d| (1..=7).contains(*d)).map(|d| *d as i32 - 1).collect();
    let chord = |bar: i64| if chords.is_empty() { 0 } else { chords[bar as usize % chords.len()] };
    let mut tracks: Vec<Value> = Vec::new();

    if kept.contains(&"drums") {
        for part in &sk.drums {
            let Some(role) = Role::from_name(&part.role).filter(|r| r.is_drum()) else { continue };
            let mut hits = bar_steps(&part.hits);
            match role {
                Role::Kick if !hits.contains(&0) => hits.insert(0, 0),
                Role::Snare | Role::Clap if hits.is_empty() => hits = vec![4, 12],
                _ => {}
            }
            let mut notes = Vec::new();
            for bar in 0..bars {
                for &h in &hits {
                    let velocity = match role {
                        Role::Hat if h % 2 == 0 => 85,
                        Role::Hat => 65,
                        _ if h % 4 == 0 => 110,
                        _ => 95,
                    };
                    notes.push(note(bar * 16 + h, 1, 60, velocity));
                }
            }
            tracks.push(json!({ "role": role.id(), "notes": notes }));
        }
    }

    if kept.contains(&"chords") && !chords.is_empty() {
        let mut notes = Vec::new();
        for bar in 0..bars {
            let d = chord(bar);
            let drop = if pitch(48 + pc, scale, d) > 59 { 12 } else { 0 };
            for k in [d, d + 2, d + 4] {
                notes.push(note(bar * 16, 16, pitch(48 + pc, scale, k) - drop, 75));
            }
        }
        tracks.push(json!({ "role": "chords", "notes": notes }));
    }

    if kept.contains(&"bass") {
        let sub = sk.bass_role.as_deref() == Some("808");
        let mut hits = bar_steps(&sk.bass_hits);
        if !hits.contains(&0) {
            hits.insert(0, 0);
        }
        hits.truncate(if sub { 4 } else { 8 });
        let mut notes = Vec::new();
        for bar in 0..bars {
            let root = pitch(36 + pc, scale, chord(bar));
            let root = if root > 47 { root - 12 } else { root };
            for (i, &h) in hits.iter().enumerate() {
                let end = hits.get(i + 1).copied().unwrap_or(16);
                notes.push(note(bar * 16 + h, end - h, root, if h % 4 == 0 { 100 } else { 90 }));
            }
        }
        tracks.push(json!({ "role": if sub { "808" } else { "bass" }, "notes": notes }));
    }

    if kept.contains(&"melody") && !sk.motif.is_empty() {
        let mut motif: Vec<MotifNote> = sk.motif.iter().copied().filter(|n| (0..16).contains(&n.step) && (1..=8).contains(&n.degree)).collect();
        motif.sort_by_key(|n| n.step);
        motif.dedup_by_key(|n| n.step);
        motif.truncate(6);
        let mut notes = Vec::new();
        for bar in 0..bars {
            // The motif follows the chords (a sequence), by the smallest move up or down.
            let mut shift = (chord(bar) - chord(0)).rem_euclid(7);
            if shift > 3 {
                shift -= 7;
            }
            for (i, n) in motif.iter().enumerate() {
                let last = i + 1 == motif.len();
                // Every other bar drops its last note, so the melody breathes.
                if last && bar % 2 == 1 && bar + 1 != bars && motif.len() > 2 {
                    continue;
                }
                let gap = motif.get(i + 1).map_or(16, |m| m.step) - n.step;
                let length = n.length.clamp(1, gap).max(gap.min(2));
                // The last bar comes home: its last note is the tonic.
                let deg = if last && bar + 1 == bars && bars > 1 { 0 } else { n.degree as i32 - 1 + shift };
                let mut key = pitch(60 + pc, scale, deg);
                while key > 88 {
                    key -= 12;
                }
                while key < 55 {
                    key += 12;
                }
                notes.push(note(bar * 16 + n.step, length, key, if n.step % 4 == 0 { 96 } else { 84 }));
            }
        }
        tracks.push(json!({ "role": "melody", "notes": notes }));
    }

    json!({ "name": sk.name.clone().unwrap_or_default(), "tracks": tracks })
}

fn seed() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0x9e37_79b9, |d| d.as_nanos() as u64) | 1
}

/// Humanising needs no model: small timing offsets (within ±0.12 step, never before 0) and velocities within ±12.
fn humanize(req: &Request, mut state: u64) -> Result<Generated, String> {
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 11) as f32 / (1u64 << 53) as f32 * 2.0 - 1.0
    };
    let tracks: Vec<Track> = req
        .context
        .iter()
        .map(|t| Track {
            role: t.role,
            notes: t
                .notes
                .iter()
                .map(|n| {
                    let offset = next() * 0.12;
                    let velocity = (f32::from(n.velocity) + next() * 12.0).round().clamp(1.0, 127.0) as u8;
                    Note { start: (n.start + offset).max(0.0), length: n.length, key: n.key, velocity }
                })
                .collect(),
        })
        .collect();
    let text = json!({ "name": Mode::Humanize.label(), "tracks": tracks }).to_string();
    crate::parse(&text, req)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(mode: Mode, bars: u8) -> Request {
        Request { mode, prompt: "trap sombre en do mineur".into(), bars, tempo: 140.0, context: Vec::new() }
    }

    fn sketch() -> Sketch {
        serde_json::from_str(
            r#"{"name":"Gloomy","tonic":"C","scale":"minor","chords":[1,6,3,7,1,4,6,5],
                "drums":[{"role":"kick","hits":[10,2,12,99]},{"role":"hat","hits":[1,0,0]},{"role":"cowbell","hits":[3]}],
                "bass_role":"808","bass_hits":[6,0,6,8,10,12,14],
                "motif":[{"step":4,"length":1,"degree":3},{"step":0,"length":2,"degree":1},{"step":8,"length":4,"degree":5}]}"#,
        )
        .unwrap()
    }

    fn keys(g: &Generated, role: Role) -> Vec<u8> {
        g.tracks.iter().find(|t| t.role == role).unwrap().notes.iter().map(|n| n.key).collect()
    }

    #[test]
    fn a_full_beat_is_in_key() {
        let r = req(Mode::Beat, 2);
        let g = crate::parse(&expand(&sketch(), &r).to_string(), &r).unwrap();
        assert_eq!(g.name, "Gloomy");
        let roles: Vec<Role> = g.tracks.iter().map(|t| t.role).collect();
        assert_eq!(roles, [Role::Kick, Role::Hat, Role::Chords, Role::Sub808, Role::Melody], "the unknown drum is dropped");
        // Kick: sorted, step 0 added, 99 dropped, the bar repeated.
        let kick: Vec<f32> = g.tracks[0].notes.iter().map(|n| n.start).collect();
        assert_eq!(kick, [0.0, 2.0, 10.0, 12.0, 16.0, 18.0, 26.0, 28.0]);
        assert_eq!(g.tracks[1].notes.len(), 4, "duplicate hats merged");
        // C minor i then VI (Ab major), two bars only: the progression is cut.
        assert_eq!(keys(&g, Role::Chords), [48, 51, 55, 56, 60, 63]);
        let minor = [0, 2, 3, 5, 7, 8, 10];
        for t in &g.tracks {
            if !t.role.is_drum() {
                assert!(t.notes.iter().all(|n| minor.contains(&(n.key % 12))), "{:?} out of C minor", t.role);
            }
        }
    }

    #[test]
    fn bass_follows_the_chord_roots() {
        let r = req(Mode::Bass, 2);
        let g = crate::parse(&expand(&sketch(), &r).to_string(), &r).unwrap();
        assert_eq!(g.tracks.len(), 1, "only the bass is kept");
        let sub = &g.tracks[0];
        assert_eq!(sub.role, Role::Sub808);
        // An 808 keeps 4 hits a bar, each held to the next: 0-6, 6-8, 8-10, 10-16.
        let first: Vec<(f32, f32)> = sub.notes.iter().take(4).map(|n| (n.start, n.length)).collect();
        assert_eq!(first, [(0.0, 6.0), (6.0, 2.0), (8.0, 2.0), (10.0, 6.0)]);
        assert_eq!(sub.notes[0].key, 36, "C");
        assert_eq!(sub.notes[4].key, 44, "Ab, the sixth degree, under 48");
    }

    #[test]
    fn the_motif_follows_the_chords_and_comes_home() {
        let r = req(Mode::Melody, 2);
        let g = crate::parse(&expand(&sketch(), &r).to_string(), &r).unwrap();
        assert_eq!(g.tracks.len(), 1);
        let m = &g.tracks[0].notes;
        assert_eq!(m.iter().map(|n| n.start).collect::<Vec<_>>(), [0.0, 4.0, 8.0, 16.0, 20.0, 24.0]);
        // Bar 1 on C minor: C Eb G. Bar 2 on Ab (degree 6, the motif two degrees down): Ab C, then home on C.
        assert_eq!(m.iter().map(|n| n.key).collect::<Vec<_>>(), [60, 63, 67, 56, 60, 60]);
        assert_eq!(m[1].length, 2.0, "a one-step note before a rest is held two steps");
    }

    #[test]
    fn major_keys_and_tonics() {
        let mut sk = sketch();
        sk.tonic = Some("G".into());
        sk.scale = Some("major".into());
        let mut r = req(Mode::Chords, 1);
        r.prompt.clear();
        let g = crate::parse(&expand(&sk, &r).to_string(), &r).unwrap();
        // G major triad, dropped under 60: G B D.
        assert_eq!(keys(&g, Role::Chords), [55, 59, 62]);
        assert_eq!(tonic_class("Eb"), 3);
        assert_eq!(tonic_class("F#"), 6);
    }

    #[test]
    fn the_users_key_and_mood_win_over_the_model() {
        // The model drifts to G major; the user asked for D minor.
        let mut sk = sketch();
        sk.tonic = Some("G".into());
        sk.scale = Some("major".into());
        let mut r = req(Mode::Chords, 1);
        r.prompt = "des accords en ré mineur".into();
        let g = crate::parse(&expand(&sk, &r).to_string(), &r).unwrap();
        assert_eq!(keys(&g, Role::Chords), [50, 53, 57], "D minor: D F A");
        // A mood alone sets the scale, the model's tonic stays.
        r.prompt = "accords mélancoliques".into();
        let g = crate::parse(&expand(&sk, &r).to_string(), &r).unwrap();
        assert_eq!(keys(&g, Role::Chords), [55, 58, 62], "G minor: G Bb D");
        assert!(sketch_prompt(&r).contains("Scale: minor (required)"));
    }

    #[test]
    fn a_melody_with_chords_keeps_both() {
        let mut r = req(Mode::Melody, 2);
        r.prompt = "Crée-moi une mélodie mélancolique à 120 BPM avec des accords de piano".into();
        let g = crate::parse(&expand(&sketch(), &r).to_string(), &r).unwrap();
        let roles: Vec<Role> = g.tracks.iter().map(|t| t.role).collect();
        assert_eq!(roles, [Role::Chords, Role::Melody]);
        r.prompt = "une mélodie triste".into();
        let g = crate::parse(&expand(&sketch(), &r).to_string(), &r).unwrap();
        assert_eq!(g.tracks.len(), 1, "the guide chords are dropped when not asked for");
    }

    #[test]
    fn an_empty_sketch_is_an_error() {
        let r = req(Mode::Melody, 1);
        assert!(crate::parse(&expand(&Sketch::default(), &r).to_string(), &r).is_err());
    }

    #[test]
    fn humanize_keeps_every_note_close() {
        let notes = vec![Note { start: 0.0, length: 1.0, key: 60, velocity: 100 }, Note { start: 4.0, length: 1.0, key: 60, velocity: 100 }];
        let mut r = req(Mode::Humanize, 1);
        r.context = vec![Track { role: Role::Kick, notes: notes.clone() }];
        let g = humanize(&r, 12345).unwrap();
        assert_eq!(g.tracks[0].notes.len(), 2);
        for (a, b) in g.tracks[0].notes.iter().zip(&notes) {
            assert!((a.start - b.start).abs() <= 0.12 && a.start >= 0.0);
            assert!(a.velocity.abs_diff(b.velocity) <= 12);
        }
    }

    #[test]
    fn helper_errors_read_in_french() {
        assert_eq!(answer(br#"{"json":"{\"a\":1}"}"#).unwrap(), r#"{"a":1}"#);
        assert!(answer(br#"{"error":"unavailable","detail":"appleIntelligenceNotEnabled"}"#).unwrap_err().contains("Réglages Système"));
        assert!(answer(br#"{"error":"generation","detail":"exceededContextWindowSize(...)"}"#).unwrap_err().contains("trop long"));
        assert!(answer(b"garbage").is_err());
        assert_eq!(answer(r#"{"text":"Votre projet est à 120 BPM."}"#.as_bytes()).unwrap(), "Votre projet est à 120 BPM.");
        assert!(answer(br#"{"text":"  "}"#).is_err());
    }

    /// The real model, on this Mac: `cargo test -p os-ai -- --ignored --nocapture apple`.
    #[test]
    #[ignore]
    fn live_apple_model() {
        for (mode, prompt) in [
            (Mode::Beat, "trap sombre en do mineur"),
            (Mode::Melody, "house joyeuse en sol majeur"),
            (Mode::Melody, "Crée-moi une mélodie mélancolique à 120 BPM avec des accords de piano"),
        ] {
            let r = Request { mode, prompt: prompt.into(), bars: 4, tempo: 130.0, context: Vec::new() };
            let g = AppleProvider::new().generate(&r).unwrap();
            println!("{mode:?} {:?}: {} notes", g.name, g.note_count());
            for t in &g.tracks {
                let notes: Vec<String> = t.notes.iter().take(12).map(|n| format!("{}:{}/{}", n.start, n.key, n.length)).collect();
                println!("  {:?} {}", t.role, notes.join(" "));
            }
        }
    }

    #[test]
    fn prompts_name_the_parts() {
        assert!(sketch_instructions(&parts(Mode::Drums)).contains("Drum hits"));
        assert!(!sketch_instructions(&parts(Mode::Drums)).contains("motif"));
        assert!(sketch_prompt(&req(Mode::Beat, 4)).contains("give 4 chords"));
        assert!(!sketch_prompt(&req(Mode::Drums, 4)).contains("chord"));
    }
}
