// Copyright (C) 2026 overclocker972
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! What the assistant knows without a model: a guide to the app's features, each tied to real menu entries (a test
//! checks every one exists, so the guide cannot point at a menu the app does not have), and the facts of the open
//! project with the gaps a few rules find in it. The model, when there is one, only puts these into words
//! (`os_ai::ask`); without one the assistant shows them as they are.

use os_model::{ChannelKind, Project};

use crate::app::State;
use crate::views::menus::{self, MENUS};

/// One feature of the guide: what it is called, the (accent-free, lower-case) words a question names it by, how to use
/// it, and the menu entries that reach it as (menu index, the entry's label).
pub struct Entry {
    pub title: &'static str,
    pub words: &'static [&'static str],
    pub text: &'static str,
    pub items: &'static [(usize, &'static str)],
}

const FILE: usize = 0;
const EDIT: usize = 1;
const ADD: usize = 2;
const PATTERNS: usize = 3;
const VIEW: usize = 4;
const OPTIONS: usize = 5;
const TOOLS: usize = 6;

pub const GUIDE: &[Entry] = &[
    Entry {
        title: "Assistant IA",
        words: &["ia", "assistant", "generer", "genere", "compose", "idee", "inspiration"],
        text: "Décris en français ce que tu veux (« mélodie mélancolique à 120 BPM avec des accords de piano »). \
               Choisis Créer, puis Générer : l'aperçu montre les notes avant tout changement ; Insérer les place dans \
               un nouveau pattern, avec un instrument Lemon Trio par partie. Cmd+Z annule l'insertion.",
        items: &[(TOOLS, menus::AI_LABEL)],
    },
    Entry {
        title: "Écrire des notes (Piano roll)",
        words: &["piano roll", "note", "notes", "melodie", "dessiner", "ecrire", "editer"],
        text: "Le Piano roll édite les notes du pattern courant pour l'instrument choisi : clic pour poser une note, \
               glisser pour la déplacer ou l'allonger, clic droit pour l'effacer.",
        items: &[(VIEW, "Piano roll")],
    },
    Entry {
        title: "Instruments",
        words: &["instrument", "synthe", "synth", "plugin", "sampler", "son", "preset", "rack", "canal"],
        text: "Le rack d'instruments liste les canaux du projet. Ajoute un synthé (Lemon Trio et les autres plugins \
               intégrés) ou un échantillonneur, puis choisis un preset pour l'entendre tout de suite.",
        items: &[(VIEW, "Instrument rack"), (ADD, "More plugins..."), (ADD, "Sampler"), (ADD, "Browse presets")],
    },
    Entry {
        title: "Batterie et rythmes",
        words: &["batterie", "drum", "kick", "snare", "caisse", "charleston", "hat", "rythme", "percu", "beat"],
        text: "Une batterie, c'est un canal par élément (Kick, Snare, Hat…). Lemon Trio a des presets de batterie \
               (Drums/Kick, Drums/Snare…). L'assistant IA peut écrire le rythme : demande « un beat trap à 140 BPM ».",
        items: &[(VIEW, "Instrument rack"), (ADD, "Browse presets"), (TOOLS, menus::AI_LABEL)],
    },
    Entry {
        title: "Accords",
        words: &["accord", "progression", "harmonie", "chord"],
        text: "L'outil de progression d'accords pose une suite d'accords dans le pattern courant ; l'assistant IA \
               peut aussi en écrire avec une mélodie.",
        items: &[(TOOLS, "Chord progression tool..."), (TOOLS, menus::AI_LABEL)],
    },
    Entry {
        title: "Patterns",
        words: &["pattern", "motif", "boucle", "cloner", "copier", "transpose", "dupliquer"],
        text: "Un pattern est un bloc de notes réutilisable. Crée-en un vide, clone-le pour une variante, ou \
               transpose-le d'un coup.",
        items: &[(PATTERNS, "New empty pattern..."), (PATTERNS, "Clone"), (PATTERNS, "Transpose..."), (PATTERNS, "Rename and colour...")],
    },
    Entry {
        title: "Arrangement (Playlist)",
        words: &["playlist", "arrange", "morceau", "structure", "clip", "piste", "timeline"],
        text: "L'arrangeur place les patterns et les clips audio dans le temps pour construire le morceau : glisse un \
               pattern sur une piste, puis étire ou copie le clip.",
        items: &[(VIEW, "Arranger"), (ADD, "Audio clip"), (ADD, "Automation clip")],
    },
    Entry {
        title: "Mixer et effets",
        words: &["mixer", "mix", "effet", "reverb", "delay", "echo", "eq", "egaliseur", "compress", "volume", "sidechain"],
        text: "Chaque instrument sort sur une piste du mixer. Une piste a 10 emplacements d'effets : choisis-en un, \
               puis règle-le dans sa fenêtre. Le Master reçoit tout.",
        items: &[(VIEW, "Mixer"), (ADD, "Effect")],
    },
    Entry {
        title: "Tempo et métronome",
        words: &["tempo", "bpm", "vitesse", "metronome", "tap", "decompte"],
        text: "Le tempo se règle dans la barre du haut (ou en tapant la pulsation). Le métronome et le décompte \
               aident à jouer en rythme.",
        items: &[(VIEW, "Tap tempo"), (OPTIONS, menus::METRONOME_LABEL), (OPTIONS, menus::PRECOUNT_LABEL)],
    },
    Entry {
        title: "Jouer et enregistrer au clavier",
        words: &["clavier", "jouer", "enregistr", "midi", "keyboard", "record"],
        text: "Le clavier de l'ordinateur peut jouer l'instrument choisi ; un clavier MIDI se règle dans les réglages \
               MIDI. Le mode pas à pas écrit une note par touche.",
        items: &[(OPTIONS, "Computer MIDI keyboard"), (OPTIONS, "MIDI settings"), (OPTIONS, menus::STEP_EDIT_LABEL)],
    },
    Entry {
        title: "Enregistrer le projet",
        words: &["sauvegard", "enregistrer le projet", "save", "version", "perdu", "backup"],
        text: "Enregistre souvent ; « nouvelle version » garde l'ancienne à côté. Une sauvegarde automatique se \
               restaure en cas de problème.",
        items: &[(FILE, "Save"), (FILE, "Save as..."), (FILE, "Save new version"), (FILE, "Restore backup...")],
    },
    Entry {
        title: "Exporter le morceau",
        words: &["export", "wav", "mp3", "rendu", "render", "partager", "fichier audio"],
        text: "L'export audio rend le morceau en WAV ou MP3 ; l'export MIDI garde les notes pour un autre logiciel.",
        items: &[(FILE, "Export audio..."), (FILE, "Export MP3..."), (FILE, "Export MIDI...")],
    },
    Entry {
        title: "Sons et échantillons",
        words: &["sample", "echantillon", "navigateur", "browser", "importer", "import", "boucle audio"],
        text: "Le navigateur parcourt tes dossiers de sons ; glisse un fichier sur le rack ou l'arrangeur. La \
               recherche trouve un son par son nom.",
        items: &[(VIEW, "Browser"), (TOOLS, "Browser find..."), (FILE, "Import")],
    },
    Entry {
        title: "Annuler",
        words: &["annuler", "undo", "retour", "erreur", "refaire", "historique"],
        text: "Annuler revient d'une étape (y compris une insertion de l'IA) ; l'historique montre toutes les étapes.",
        items: &[(EDIT, "Undo"), (VIEW, "Undo history")],
    },
    Entry {
        title: "Réglages audio",
        words: &["audio", "carte son", "latence", "pas de son", "silence", "gresille", "craque", "sortie"],
        text: "Les réglages audio choisissent la sortie et la taille du tampon (plus grand = moins de craquements, plus \
               de latence). « Couper le son » arrête tout ce qui joue.",
        items: &[(OPTIONS, "Audio settings"), (TOOLS, "Stop sound")],
    },
    Entry {
        title: "Apparence",
        words: &["theme", "couleur", "fond", "apparence", "look", "liquid", "glass", "wallpaper"],
        text: "Les réglages du thème changent les couleurs de l'interface ; un fond d'écran (image ou vidéo) se choisit \
               dans le menu Fond.",
        items: &[(OPTIONS, "Theme settings"), (VIEW, "Background")],
    },
];

/// The menu entry `(menu, label)`, if the menus have it.
fn find(menu: usize, label: &str) -> Option<&'static menus::Item> {
    MENUS.get(menu)?.cols.iter().flat_map(|(_, items)| items.iter()).find(|i| i.label == label && i.kind == menus::Kind::Item)
}

/// A shortcut as a Mac keyboard has it: Ctrl is Cmd there (spelt out: the UI faces may lack the Cmd sign).
fn mac_keys(s: &str) -> String {
    s.replace("Ctrl+", "Cmd+")
}

/// Where an entry is: « TOOLS ▸ Assistant IA... (Cmd+I) ».
pub fn path(menu: usize, label: &str) -> Option<String> {
    let item = find(menu, label)?;
    let title = MENUS[menu].title;
    let keys = menus::shortcut_now(item);
    let sub = if item.sub { " ▸" } else { "" };
    Some(if keys.is_empty() { format!("{title} ▸ {label}{sub}") } else { format!("{title} ▸ {label}{sub} ({})", mac_keys(keys)) })
}

impl Entry {
    /// The entry in full: title, how to, and where.
    pub fn describe(&self) -> String {
        let paths: Vec<String> = self.items.iter().filter_map(|&(m, l)| path(m, l)).collect();
        format!("{} : {}\nOù : {}", self.title, self.text, paths.join(" ; "))
    }

    /// The entry in a line: title and where.
    fn line(&self) -> String {
        let paths: Vec<String> = self.items.iter().filter_map(|&(m, l)| path(m, l)).collect();
        format!("{} ({})", self.title, paths.join(" ; "))
    }

    fn score(&self, q: &str) -> usize {
        self.words.iter().filter(|w| q.contains(*w)).map(|w| w.len().max(3)).sum()
    }
}

/// Lower case without French accents, so « éffet » and « effet » match the same word.
fn plain(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            c => c,
        })
        .collect()
}

/// The guide entries a question names, best first (at most three).
pub fn matches(question: &str) -> Vec<&'static Entry> {
    let q = format!(" {} ", plain(question));
    let mut scored: Vec<(usize, usize, &Entry)> = GUIDE.iter().enumerate().map(|(i, e)| (e.score(&q), i, e)).filter(|(s, _, _)| *s > 0).collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    scored.into_iter().take(3).map(|(_, _, e)| e).collect()
}

/// The facts for a how-to question: the entries it names in full, then every other feature in a line.
pub fn howto_facts(question: &str) -> String {
    let found = matches(question);
    let mut out: Vec<String> = found.iter().map(|e| e.describe()).collect();
    out.push("Autres fonctions de GreenLemonStudio :".into());
    out.extend(GUIDE.iter().filter(|e| !found.iter().any(|f| std::ptr::eq(*f, *e))).map(|e| format!("- {}", e.line())));
    out.join("\n")
}

const NAMES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];

/// A key as the app names it (60 = C5).
fn key_name(key: u16) -> String {
    format!("{}{}", NAMES[usize::from(key % 12)], key / 12)
}

/// What a channel is, in words: « synthé Lemon Trio », « échantillonneur (kick.wav) ».
fn channel_kind(ch: &os_model::Channel) -> String {
    match ch.kind {
        ChannelKind::Sampler => match ch.sample_path.as_deref().and_then(|p| p.rsplit(['/', '\\']).next()).filter(|n| !n.is_empty()) {
            Some(file) => format!("échantillonneur ({file})"),
            None => "échantillonneur vide".into(),
        },
        ChannelKind::Plugin => match crate::project_plugins::plugin_title(ch) {
            Some(t) if t == crate::osc3::LEMON_TRIO => "synthé Lemon Trio".into(),
            Some(t) => format!("plugin {t}"),
            None => "plugin".into(),
        },
        ChannelKind::Layer => "layer (plusieurs instruments)".into(),
        ChannelKind::AudioClip => "clip audio".into(),
        ChannelKind::Automation => "automation".into(),
        ChannelKind::Other(_) => "autre".into(),
    }
}

fn channel_name(ch: &os_model::Channel) -> String {
    ch.name.clone().filter(|n| !n.trim().is_empty()).unwrap_or_else(|| format!("Canal {}", ch.index + 1))
}

/// Whether a channel plays drums, from its name or its preset (« Kick », « Drums/Snare »).
fn is_drum(ch: &os_model::Channel) -> bool {
    let name = ch.name.as_deref().unwrap_or("");
    os_ai::Role::from_name(name).is_some_and(|r| r.is_drum()) || {
        let n = plain(name);
        ["kick", "snare", "hat", "clap", "drum", "perc", "batterie", "808"].iter().any(|w| n.contains(w))
    }
}

/// The open project in facts, one a line, for the model to read (and the user, when there is no model).
pub fn facts(s: &State) -> String {
    project_facts(&s.session.project, s.tempo(), crate::edit::playlist::ppq(&s.session))
}

fn project_facts(p: &Project, tempo: f64, ppq: u32) -> String {
    let mut out = Vec::new();
    let (num, den) = p.bar();
    let bar_ticks = (u64::from(ppq) * 4 * u64::from(num.max(1)) / u64::from(den.max(1))).max(1);
    out.push(format!("Tempo : {tempo:.0} BPM. Mesure : {num}/{den}."));

    out.push(format!("Instruments ({}) :", p.channels.len()));
    for ch in p.channels.iter().take(24) {
        let muted = if ch.enabled { "" } else { ", coupé" };
        out.push(format!("- {} : {}{muted}", channel_name(ch), channel_kind(ch)));
    }
    if p.channels.len() > 24 {
        out.push(format!("- … et {} autres", p.channels.len() - 24));
    }

    let used: Vec<&os_model::Pattern> = p.patterns.iter().filter(|pt| !pt.notes.is_empty()).collect();
    out.push(format!("Patterns ({}, dont {} avec des notes) :", p.patterns.len(), used.len()));
    for pt in used.iter().take(16) {
        let lo = pt.notes.iter().map(|n| n.key).min().unwrap_or(0);
        let hi = pt.notes.iter().map(|n| n.key).max().unwrap_or(0);
        let end = pt.notes.iter().map(|n| u64::from(n.position) + u64::from(n.length)).max().unwrap_or(0);
        let bars = end.div_ceil(bar_ticks).max(1);
        let mut chans: Vec<String> = Vec::new();
        for n in &pt.notes {
            let name = p.channels.iter().find(|c| c.index == n.channel).map_or_else(|| format!("Canal {}", n.channel + 1), channel_name);
            if !chans.contains(&name) {
                chans.push(name);
            }
        }
        let name = pt.name.clone().filter(|n| !n.trim().is_empty()).unwrap_or_else(|| format!("Pattern {}", pt.number));
        out.push(format!(
            "- {name} : {} notes, {} à {}, {bars} mesure{}, joué par {}",
            pt.notes.len(),
            key_name(lo),
            key_name(hi),
            if bars > 1 { "s" } else { "" },
            chans.join(", ")
        ));
    }

    let clips = p.arrangement().map_or(&[][..], |a| &a.clips[..]);
    if clips.is_empty() {
        out.push("Playlist : vide.".into());
    } else {
        let end = clips.iter().map(|c| u64::from(c.position) + u64::from(c.length)).max().unwrap_or(0);
        let mut tracks: Vec<u16> = clips.iter().map(|c| c.track).collect();
        tracks.sort_unstable();
        tracks.dedup();
        out.push(format!("Playlist : {} clips sur {} pistes, {} mesures en tout.", clips.len(), tracks.len(), end.div_ceil(bar_ticks)));
    }

    let mut effects = 0;
    for t in &p.mixer {
        let slots: Vec<String> = t.slots.iter().flatten().map(crate::project_plugins::slot_title).collect();
        if slots.is_empty() {
            continue;
        }
        effects += slots.len();
        let name = match (&t.name, t.index) {
            (Some(n), _) if !n.trim().is_empty() => n.clone(),
            (_, 0) => "Master".into(),
            (_, i) => format!("Piste {i}"),
        };
        out.push(format!("Mixer, {name} : {}", slots.join(", ")));
    }
    if effects == 0 {
        out.push("Mixer : aucun effet.".into());
    }

    let found = findings(p);
    if !found.is_empty() {
        out.push("Constats :".into());
        out.extend(found.into_iter().map(|f| format!("- {f}")));
    }
    out.join("\n")
}

/// What a few rules find missing in the project, in words.
pub fn findings(p: &Project) -> Vec<String> {
    let mut out = Vec::new();
    let instruments: Vec<&os_model::Channel> = p.channels.iter().filter(|c| !matches!(c.kind, ChannelKind::AudioClip | ChannelKind::Automation)).collect();
    if instruments.is_empty() {
        out.push("Le projet n'a aucun instrument : ajoute un synthé ou demande une création à l'IA.".into());
        return out;
    }
    let notes: usize = p.patterns.iter().map(|pt| pt.notes.len()).sum();
    if notes == 0 {
        out.push("Aucune note écrite pour l'instant.".into());
    }
    if !instruments.iter().any(|c| is_drum(c)) {
        out.push("Pas de batterie repérée (aucun canal Kick, Snare, Hat…).".into());
    }
    let silent: Vec<String> = instruments.iter().filter(|c| !p.patterns.iter().any(|pt| pt.notes.iter().any(|n| n.channel == c.index))).map(|c| channel_name(c)).collect();
    if notes > 0 && !silent.is_empty() {
        out.push(format!("Instruments sans aucune note : {}.", silent.join(", ")));
    }
    let empty = p.patterns.iter().filter(|pt| pt.notes.is_empty()).count();
    if empty > 0 && notes > 0 {
        out.push(format!("{empty} pattern{} vide{}.", if empty > 1 { "s" } else { "" }, if empty > 1 { "s" } else { "" }));
    }
    if notes > 0 && p.arrangement().is_none_or(|a| a.clips.is_empty()) {
        out.push("La playlist est vide : les patterns ne sont pas encore placés dans le morceau.".into());
    }
    if p.mixer.iter().all(|t| t.slots.iter().all(Option::is_none)) {
        out.push("Aucun effet dans le mixer (réverbération, delay, égaliseur…).".into());
    }
    out
}

/// The facts for an analysis: the project, then the features the ideas may cite.
pub fn analyze_facts(s: &State) -> String {
    let mut out = facts(s);
    out.push_str("\nFonctions disponibles :\n");
    out.push_str(&GUIDE.iter().map(|e| format!("- {}", e.line())).collect::<Vec<_>>().join("\n"));
    out
}

/// The answer without a model: the facts as they are, said to come from the app and not from an AI.
pub fn local_answer(topic: os_ai::ask::Topic, question: &str, s: &State, why: &str) -> String {
    let head = format!("Pas de réponse de l'IA ({why}). Voici ce que l'application sait d'elle-même :\n\n");
    match topic {
        os_ai::ask::Topic::Analyze => {
            let found = findings(&s.session.project);
            let body = if found.is_empty() {
                "Rien ne manque selon les règles de base : instruments, notes, batterie, playlist et effets sont là.".to_string()
            } else {
                found.iter().map(|f| format!("• {f}")).collect::<Vec<_>>().join("\n")
            };
            format!("{head}{}\n\n{body}", facts(s).lines().next().unwrap_or_default())
        }
        os_ai::ask::Topic::Howto => {
            let found = matches(question);
            if found.is_empty() {
                let titles: Vec<&str> = GUIDE.iter().map(|e| e.title).collect();
                format!("{head}Je ne trouve pas cette fonction dans le guide. Sujets connus : {}.", titles.join(", "))
            } else {
                format!("{head}{}", found.iter().map(|e| e.describe()).collect::<Vec<_>>().join("\n\n"))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_guide_entry_points_at_a_real_menu_entry() {
        for e in GUIDE {
            assert!(!e.items.is_empty(), "{}", e.title);
            for &(m, l) in e.items {
                let item = find(m, l).unwrap_or_else(|| panic!("« {} » cites {} ▸ {l}, not in the menus", e.title, MENUS[m].title));
                assert!(menus::works(m, item), "« {} » cites {} ▸ {l}, which does nothing in this build", e.title, MENUS[m].title);
            }
            for w in e.words {
                assert_eq!(*w, plain(w), "« {} »: keyword {w} must be plain lower case", e.title);
            }
        }
    }

    #[test]
    fn paths_show_mac_keys() {
        assert_eq!(path(TOOLS, menus::AI_LABEL).unwrap(), "TOOLS ▸ Assistant IA... (Cmd+I)");
        assert_eq!(path(FILE, "Save as...").unwrap(), "FILE ▸ Save as... (Shift+Cmd+S)");
        assert_eq!(path(ADD, "Effect").unwrap(), "ADD ▸ Effect ▸");
        assert!(path(FILE, "No such entry").is_none());
    }

    #[test]
    fn questions_find_their_entries() {
        let first = |q: &str| matches(q).first().map(|e| e.title);
        assert_eq!(first("Comment j'ajoute une réverbération ?"), Some("Mixer et effets"));
        assert_eq!(first("comment exporter en MP3"), Some("Exporter le morceau"));
        assert_eq!(first("Où est l'IA ?"), Some("Assistant IA"));
        assert_eq!(first("je veux changer le BPM"), Some("Tempo et métronome"));
        assert!(matches("xyzzy").is_empty());
        let f = howto_facts("ajouter un effet");
        assert!(f.starts_with("Mixer et effets : "), "{f}");
        assert!(f.contains("VIEW ▸ Mixer (F9)"));
        assert!(f.contains("- Assistant IA (TOOLS ▸ Assistant IA... (Cmd+I))"));
    }

    fn trio(index: u16, name: &str) -> os_model::Channel {
        let mut p = Project::default();
        crate::projects::add_plugin_channel(&mut p, crate::osc3::LEMON_TRIO);
        let mut ch = p.channels.pop().unwrap();
        ch.index = index;
        ch.name = Some(name.into());
        ch
    }

    #[test]
    fn facts_describe_the_project_and_its_gaps() {
        let mut p = Project::default();
        p.channels = vec![trio(0, "Piano"), trio(1, "Bass")];
        let mut pt = os_model::Pattern::default();
        pt.number = 1;
        pt.name = Some("Intro".into());
        pt.notes = (0..4).map(|i| os_model::Note { length: 96, key: 60 + i as u16, velocity: 100, ..os_model::Note::step(0, i * 96) }).collect();
        p.patterns = vec![pt, os_model::Pattern { number: 2, ..Default::default() }];
        let f = project_facts(&p, 120.0, 96);
        assert!(f.starts_with("Tempo : 120 BPM. Mesure : 4/4."), "{f}");
        assert!(f.contains("- Piano : synthé Lemon Trio"), "{f}");
        assert!(f.contains("- Intro : 4 notes, C5 à D#5, 1 mesure, joué par Piano"), "{f}");
        assert!(f.contains("Playlist : vide."));
        assert!(f.contains("Pas de batterie"));
        assert!(f.contains("Instruments sans aucune note : Bass."));
        assert!(f.contains("1 pattern vide."));
        assert!(f.contains("Aucun effet dans le mixer"));
        assert_eq!(findings(&Project::default()).len(), 1, "an empty project only says it has no instrument");
    }
}
