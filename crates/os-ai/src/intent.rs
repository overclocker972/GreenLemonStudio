// Copyright (C) 2026 overclocker972
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Reads a request written in French or English (« Crée-moi une mélodie mélancolique à 120 BPM avec des accords de
//! piano ») into what the app can act on without a model: the task, the parts asked for, the tempo, the key, the
//! length and the sound. A model still writes the music; this makes the hard facts (tempo, key, parts) requirements
//! instead of hints, and lets the app pick the right mode, apply the tempo and load a fitting instrument.

use crate::Mode;

/// What the user wants done.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Task {
    /// Make music (a pattern is inserted after the user validates it).
    #[default]
    Create,
    /// Look at the project and comment on it.
    Analyze,
    /// A question about the app or about music: answered in text.
    Question,
}

/// A key: a pitch class (0 = C … 11 = B) and a scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Key {
    pub tonic: u8,
    pub minor: bool,
}

const LETTERS: [&str; 12] = ["C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"];
const SOLFEGE: [&str; 12] = ["do", "do♯", "ré", "mi♭", "mi", "fa", "fa♯", "sol", "la♭", "la", "si♭", "si"];

impl Key {
    /// The tonic as a letter: "C", "F#", "Bb".
    pub fn tonic_name(self) -> &'static str {
        LETTERS[usize::from(self.tonic % 12)]
    }

    /// "C minor", for a prompt.
    pub fn english(self) -> String {
        format!("{} {}", self.tonic_name(), if self.minor { "minor" } else { "major" })
    }

    /// "do mineur", for the user.
    pub fn french(self) -> String {
        format!("{} {}", SOLFEGE[usize::from(self.tonic % 12)], if self.minor { "mineur" } else { "majeur" })
    }
}

/// A sound the user named, matched to a factory preset of the Lemon Trio synth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timbre {
    Piano,
    Organ,
    Bell,
    Strings,
    Pad,
    Lead,
    Pluck,
}

impl Timbre {
    /// The Lemon Trio factory preset (folder/name, without the extension) that comes closest.
    pub fn trio_preset(self) -> &'static str {
        match self {
            Timbre::Piano => "Keys and bells/Digital keys",
            Timbre::Organ => "Keys and bells/Organ",
            Timbre::Bell => "Keys and bells/Bell",
            Timbre::Strings => "Strings and pads/Smooth string",
            Timbre::Pad => "Strings and pads/Tech pad",
            Timbre::Lead => "Leads/Trance lead",
            Timbre::Pluck => "Keys and bells/Chime synth",
        }
    }

    pub fn french(self) -> &'static str {
        match self {
            Timbre::Piano => "piano",
            Timbre::Organ => "orgue",
            Timbre::Bell => "cloches",
            Timbre::Strings => "cordes",
            Timbre::Pad => "nappe",
            Timbre::Lead => "lead",
            Timbre::Pluck => "pluck",
        }
    }
}

/// What a request asks for. Every field is `None` (or false) when the words do not say.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Intent {
    pub task: Task,
    /// The mode the words point to.
    pub mode: Option<Mode>,
    /// A melody or a bass line *with* its chords kept as a track of their own.
    pub with_chords: bool,
    pub tempo: Option<f32>,
    /// The key, when a tonic is named (its scale from the words, the mood, or major).
    pub key: Option<Key>,
    /// The scale alone, from a mood (« mélancolique ») or « mineur » with no tonic.
    pub minor: Option<bool>,
    pub bars: Option<u8>,
    pub timbre: Option<Timbre>,
}

impl Intent {
    /// One line in French of what was understood, for the assistant's window ("" when nothing was).
    pub fn summary(&self) -> String {
        let mut v: Vec<String> = Vec::new();
        if let Some(m) = self.mode {
            v.push(if self.with_chords { format!("{} + accords", m.label()) } else { m.label().to_string() });
        }
        if let Some(k) = self.key {
            v.push(k.french());
        } else if let Some(minor) = self.minor {
            v.push(if minor { "mineur".into() } else { "majeur".into() });
        }
        if let Some(t) = self.tempo {
            v.push(format!("{t:.0} BPM"));
        }
        if let Some(b) = self.bars {
            v.push(format!("{b} mesure{}", if b == 1 { "" } else { "s" }));
        }
        if let Some(t) = self.timbre {
            v.push(t.french().to_string());
        }
        v.join(" · ")
    }

    /// The scale to use: the key's, else the mood's.
    pub fn is_minor(&self) -> Option<bool> {
        self.key.map(|k| k.minor).or(self.minor)
    }
}

/// Lowercase without accents, so « mélodie », « Mélodie » and « melodie » read the same.
fn fold(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            '♯' => '#',
            '♭' => 'b',
            '’' => '\'',
            c => c,
        })
        .collect()
}

/// Words: runs of letters, digits and '#'. "120bpm" stays one word; [`split_number`] separates it.
fn words(folded: &str) -> Vec<String> {
    folded.split(|c: char| !(c.is_alphanumeric() || c == '#')).filter(|w| !w.is_empty()).map(str::to_string).collect()
}

/// "120bpm" → (120, "bpm"); "120" → (120, "").
fn split_number(w: &str) -> Option<(u32, &str)> {
    let digits = w.find(|c: char| !c.is_ascii_digit()).unwrap_or(w.len());
    if digits == 0 {
        return None;
    }
    Some((w[..digits].parse().ok()?, &w[digits..]))
}

fn number_word(w: &str) -> Option<u32> {
    Some(match w {
        "un" | "une" | "one" => 1,
        "deux" | "two" => 2,
        "trois" | "three" => 3,
        "quatre" | "four" => 4,
        "cinq" | "five" => 5,
        "six" => 6,
        "huit" | "eight" => 8,
        "douze" | "twelve" => 12,
        "seize" | "sixteen" => 16,
        _ => split_number(w).filter(|(_, rest)| rest.is_empty())?.0,
    })
}

fn any(ws: &[String], set: &[&str]) -> bool {
    ws.iter().any(|w| set.contains(&w.as_str()))
}

/// Words that start with one of `stems` ("accord" matches « accords »).
fn any_stem(ws: &[String], stems: &[&str]) -> bool {
    ws.iter().any(|w| stems.iter().any(|s| w.starts_with(s)))
}

fn tempo(ws: &[String]) -> Option<f32> {
    let ok = |n: u32| (40..=300).contains(&n).then_some(n as f32);
    for (i, w) in ws.iter().enumerate() {
        if let Some((n, rest)) = split_number(w) {
            let next = ws.get(i + 1).map(String::as_str);
            if rest == "bpm" || (rest.is_empty() && matches!(next, Some("bpm" | "battements" | "bps"))) {
                return ok(n);
            }
        }
        if matches!(w.as_str(), "tempo" | "bpm") {
            // « tempo 120 », « tempo de 120 », « tempo à 120 », « BPM 120 ».
            let n = ws.iter().skip(i + 1).take(2).find_map(|w| split_number(w).filter(|(_, r)| r.is_empty()));
            if let Some((n, _)) = n {
                return ok(n);
            }
        }
    }
    None
}

fn bars(ws: &[String]) -> Option<u8> {
    for (i, w) in ws.iter().enumerate().skip(1) {
        if matches!(w.as_str(), "mesure" | "mesures" | "bar" | "bars" | "measure" | "measures") {
            if let Some(n) = number_word(&ws[i - 1]) {
                return Some(n.clamp(1, u32::from(crate::MAX_BARS)) as u8);
            }
        }
    }
    None
}

/// A note name and the accidental glued to it: "do", "re#", "c#", "eb", "sib".
fn note_class(w: &str, letters: bool) -> Option<u8> {
    const SOL: [(&str, u8); 7] = [("do", 0), ("re", 2), ("mi", 4), ("fa", 5), ("sol", 7), ("la", 9), ("si", 11)];
    const LET: [(&str, u8); 7] = [("c", 0), ("d", 2), ("e", 4), ("f", 5), ("g", 7), ("a", 9), ("b", 11)];
    let table: &[(&str, u8)] = if letters { &LET } else { &SOL };
    for (name, pc) in table {
        if let Some(rest) = w.strip_prefix(name) {
            let shift: i32 = match rest {
                "" => 0,
                "#" => 1,
                "b" => -1,
                _ => continue,
            };
            return Some((i32::from(*pc) + shift).rem_euclid(12) as u8);
        }
    }
    None
}

fn scale_word(w: &str) -> Option<bool> {
    match w {
        "mineur" | "mineure" | "minor" | "min" => Some(true),
        "majeur" | "majeure" | "major" | "maj" => Some(false),
        _ => None,
    }
}

/// A tonic named in the words, with the scale written after it if any. Since « la », « si », « mi » and "a" are
/// everyday words, a name counts only with a scale after it (« la mineur », "A minor"), or after a cue
/// (« en ré », "in Eb", « tonalité de sol », "key of D"); a chord-style name ("Am", "C#m") needs a cue or an accidental.
fn key(ws: &[String]) -> Option<(u8, Option<bool>)> {
    let prev = |i: usize, k: usize| i.checked_sub(k).map(|j| ws[j].as_str());
    let named = |w: Option<&str>| matches!(w, Some("tonalite" | "key" | "gamme"));
    for (i, w) in ws.iter().enumerate() {
        let strong = named(prev(i, 1)) || (matches!(prev(i, 1), Some("de" | "d" | "of")) && named(prev(i, 2)));
        let cue = strong || matches!(prev(i, 1), Some("en" | "in"));
        for letters in [false, true] {
            let (base, compact) = match (letters, w.strip_suffix("maj"), w.strip_suffix('m')) {
                (true, Some(b), _) if !b.is_empty() => (b, Some(false)),
                (true, _, Some(b)) if !b.is_empty() => (b, Some(true)),
                _ => (w.as_str(), None),
            };
            let Some(mut pc) = note_class(base, letters) else { continue };
            let mut j = i + 1;
            // An accidental written apart: « fa dièse », « si bémol », "F sharp".
            let shift = match ws.get(j).map(String::as_str) {
                Some("diese" | "sharp" | "#") => 1,
                Some("bemol" | "flat") => 11,
                _ => 0,
            };
            if shift != 0 {
                pc = (pc + shift) % 12;
                j += 1;
            }
            let after = ws.get(j).and_then(|w| scale_word(w));
            let glued = base.len() == 2 && (base.ends_with('#') || base.ends_with('b'));
            let ok = if compact.is_some() {
                cue || (letters && glued)
            } else if after.is_some() {
                true
            } else if letters {
                strong || (cue && (glued || shift != 0 || matches!(base, "c" | "d" | "f" | "g")))
            } else {
                cue
            };
            if ok {
                return Some((pc, compact.or(after)));
            }
        }
    }
    None
}

/// Reads `text`.
pub fn read(text: &str) -> Intent {
    let folded = fold(text);
    let ws = words(&folded);
    let mut it = Intent { tempo: tempo(&ws), bars: bars(&ws), ..Intent::default() };

    let mood_minor = any_stem(&ws, &["melancol", "trist", "sombre", "dark", "sad", "nostalg", "mysteri", "inquiet", "angoiss", "emouvant", "pluvieu", "lofi"]);
    let mood_major = any_stem(&ws, &["joyeu", "gai", "heureu", "happy", "joyful", "lumineu", "ensoleil", "festi", "uplift", "bright", "positi", "estival"]);
    let mood = match (mood_minor, mood_major) {
        (true, false) => Some(true),
        (false, true) => Some(false),
        _ => None,
    };
    let any_minor = ws.iter().any(|w| matches!(w.as_str(), "mineur" | "mineure" | "minor"));
    let any_major = ws.iter().any(|w| matches!(w.as_str(), "majeur" | "majeure" | "major"));
    let written = match (any_minor, any_major) {
        (true, false) => Some(true),
        (false, true) => Some(false),
        _ => None,
    };
    if let Some((tonic, scale)) = key(&ws) {
        let minor = scale.or(written).or(mood).unwrap_or(false);
        it.key = Some(Key { tonic, minor });
    }
    it.minor = it.key.map(|k| k.minor).or(written).or(mood);

    it.timbre = if any_stem(&ws, &["piano", "keys", "rhodes", "clavier", "epiano"]) {
        Some(Timbre::Piano)
    } else if any_stem(&ws, &["orgue", "organ"]) {
        Some(Timbre::Organ)
    } else if any_stem(&ws, &["cloche", "bell", "glock", "celesta", "carillon"]) {
        Some(Timbre::Bell)
    } else if any_stem(&ws, &["corde", "string", "violon", "violin", "cello", "violoncelle"]) {
        Some(Timbre::Strings)
    } else if any_stem(&ws, &["nappe", "pad"]) {
        Some(Timbre::Pad)
    } else if any_stem(&ws, &["pluck"]) {
        Some(Timbre::Pluck)
    } else if any(&ws, &["lead", "synthe", "synth"]) {
        Some(Timbre::Lead)
    } else {
        None
    };

    let melody = any_stem(&ws, &["melodi", "melody", "topline", "theme", "motif", "riff", "hook"]) || any(&ws, &["lead"]);
    let chords = any_stem(&ws, &["accord", "chord", "progression", "harmonie", "grille"]);
    let bass = any_stem(&ws, &["basse", "bass", "808"]) || any(&ws, &["sub"]);
    let drums = any_stem(&ws, &["batterie", "drum", "percu", "rythm", "rhythm", "groove", "kick", "snare", "caisse", "charley", "charleston", "hihat", "hat"]);
    let full = any_stem(&ws, &["beat", "morceau", "complet", "chanson", "song"]) || any(&ws, &["instru", "instrumental", "instrumentale", "prod", "track"]);

    it.mode = if any_stem(&ws, &["humanis", "humaniz"]) {
        Some(Mode::Humanize)
    } else if any_stem(&ws, &["variation"]) || any(&ws, &["varie", "varier", "vary"]) {
        Some(Mode::Variation)
    } else if any_stem(&ws, &["continu", "prolong"]) || folded.contains("la suite") {
        Some(Mode::Continue)
    } else if any_stem(&ws, &["harmonis", "harmoniz", "contrechant"]) {
        Some(Mode::Harmonize)
    } else {
        let tonal = [melody, chords, bass].iter().filter(|p| **p).count();
        if full || (drums && tonal > 0) || tonal == 3 {
            Some(Mode::Beat)
        } else if melody {
            it.with_chords = chords;
            Some(Mode::Melody)
        } else if bass {
            it.with_chords = chords;
            Some(Mode::Bass)
        } else if chords || (it.timbre.is_some() && it.timbre != Some(Timbre::Lead)) {
            // « Des accords de piano », « un pad » : a sound with no part named plays chords.
            Some(Mode::Chords)
        } else if drums {
            Some(Mode::Drums)
        } else if it.timbre == Some(Timbre::Lead) {
            Some(Mode::Melody)
        } else {
            None
        }
    };

    let create = any_stem(&ws, &["cree", "creer", "fais", "fait", "faire", "genere", "compos", "ecri", "make", "create", "generat", "write", "donne", "propose", "invente", "ajoute", "add", "joue"]);
    let analyze = any_stem(&ws, &["analys", "analyz", "diagnosti", "critique", "evalue", "review"]) || folded.contains("ton avis") || folded.contains("ce que tu penses");
    // « Comment… », "How…": a how-to, even when it names something to make. A plain "?" asks only with nothing to make.
    let how = ws.first().is_some_and(|w| {
        matches!(w.as_str(), "comment" | "how" | "pourquoi" | "why" | "ou" | "where" | "what" | "quoi" | "explique" | "aide" | "help")
    });
    let asks = folded.trim_end().ends_with('?');
    it.task = if analyze && !create {
        Task::Analyze
    } else if how || (asks && !(create && it.mode.is_some())) {
        Task::Question
    } else {
        Task::Create
    };
    if it.task != Task::Create {
        it.mode = None;
        it.with_chords = false;
    }
    it
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_brief_example() {
        let it = read("Crée-moi une mélodie mélancolique à 120 BPM avec des accords de piano");
        assert_eq!(it.task, Task::Create);
        assert_eq!(it.mode, Some(Mode::Melody));
        assert!(it.with_chords);
        assert_eq!(it.tempo, Some(120.0));
        assert_eq!(it.minor, Some(true));
        assert_eq!(it.key, None);
        assert_eq!(it.timbre, Some(Timbre::Piano));
        assert_eq!(it.summary(), "Mélodie + accords · mineur · 120 BPM · piano");
    }

    #[test]
    fn keys() {
        let k = |s: &str| read(s).key;
        assert_eq!(k("une trap sombre en do mineur"), Some(Key { tonic: 0, minor: true }));
        assert_eq!(k("accords en la mineur"), Some(Key { tonic: 9, minor: true }));
        assert_eq!(k("basse en fa dièse mineur"), Some(Key { tonic: 6, minor: true }));
        assert_eq!(k("mélodie en si bémol majeur"), Some(Key { tonic: 10, minor: false }));
        assert_eq!(k("a sad melody in A minor"), Some(Key { tonic: 9, minor: true }));
        assert_eq!(k("chords in Eb"), Some(Key { tonic: 3, minor: false }));
        assert_eq!(k("progression en Am"), Some(Key { tonic: 9, minor: true }));
        assert_eq!(k("un beat en C#m à 140 bpm"), Some(Key { tonic: 1, minor: true }));
        assert_eq!(k("tonalité de ré, ambiance joyeuse"), Some(Key { tonic: 2, minor: false }));
        assert_eq!(k("mélodie triste en sol"), Some(Key { tonic: 7, minor: true }));
        // Everyday words are not keys.
        assert_eq!(k("fais-moi la mélodie si possible"), None);
        assert_eq!(k("I am making a beat"), None);
        assert_eq!(k("une basse à la 808"), None);
        assert_eq!(k("crée une mélodie de piano"), None);
    }

    #[test]
    fn tempo_and_length() {
        assert_eq!(read("un beat à 140bpm").tempo, Some(140.0));
        assert_eq!(read("tempo de 95, 8 mesures").tempo, Some(95.0));
        assert_eq!(read("tempo de 95, 8 mesures").bars, Some(8));
        assert_eq!(read("deux mesures de batterie").bars, Some(2));
        assert_eq!(read("100 mesures").bars, Some(16));
        assert_eq!(read("999 bpm").tempo, None);
        assert_eq!(read("une mélodie").tempo, None);
    }

    #[test]
    fn modes() {
        let m = |s: &str| read(s).mode;
        assert_eq!(m("fais-moi une batterie house"), Some(Mode::Drums));
        assert_eq!(m("une ligne de basse 808"), Some(Mode::Bass));
        assert_eq!(m("des accords de piano"), Some(Mode::Chords));
        assert_eq!(m("une nappe de cordes"), Some(Mode::Chords));
        assert_eq!(m("crée un beat trap complet"), Some(Mode::Beat));
        assert_eq!(m("batterie et basse"), Some(Mode::Beat));
        assert_eq!(m("humanise ce pattern"), Some(Mode::Humanize));
        assert_eq!(m("continue mon pattern"), Some(Mode::Continue));
        assert_eq!(m("une variation de ce pattern"), Some(Mode::Variation));
        assert_eq!(m("harmonise ma mélodie"), Some(Mode::Harmonize));
        assert_eq!(m("quelque chose de doux"), None);
        let b = read("une basse qui suit des accords de jazz");
        assert_eq!((b.mode, b.with_chords), (Some(Mode::Bass), true));
    }

    #[test]
    fn tasks() {
        assert_eq!(read("Comment j'ajoute un effet de reverb ?").task, Task::Question);
        assert_eq!(read("Analyse mon projet").task, Task::Analyze);
        assert_eq!(read("qu'est-ce que tu penses de mon mix ?").task, Task::Analyze);
        assert_eq!(read("Quel instrument pour une ambiance chill ?").task, Task::Question);
        assert_eq!(read("Peux-tu me faire une mélodie en ré mineur ?").task, Task::Create);
        assert_eq!(read("trap sombre").task, Task::Create);
        assert_eq!(read("Comment marche le piano roll ?").mode, None);
    }
}
