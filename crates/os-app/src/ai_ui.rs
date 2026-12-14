// Copyright (C) 2026 ItsAlphaNeon
// Copyright (C) 2026 overclocker972
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! The AI assistant's form (GreenLemonStudio), opened with Cmd+I: a prompt, a mode, a provider (Apple's on-device
//! model by default on a Mac, Claude with an API key, or Ollama for a local model), a preview of what came back, and its insertion into a new pattern as one undo step.
//!
//! The provider runs on a thread of its own (never the UI's, never the audio's); its answer comes back through a
//! channel that `App::ai_tick` polls, and lands in the form if it is still open. The Claude key is kept in the macOS
//! Keychain (`os_ai::keychain`), never in the preferences or the project.

use std::sync::mpsc::{self, Receiver, TryRecvError};

use os_ai::{Generated, Mode, MusicAiProvider, Request, Role, Track};

use crate::app::{App, State};
use crate::dialog::{Answer, Body, Field, Reply};
use crate::keys::{Key, NamedKey};
use crate::project_forms::{FHit, Form};

/// The undo step an insertion makes.
pub const STEP: &str = "AI pattern";
pub const TITLE: &str = "Assistant IA";
/// The pattern lengths offered, in bars.
pub const BARS: [u8; 5] = [1, 2, 4, 8, 16];

const PREF_PROVIDER: &str = "ai.provider";
const PREF_MODEL: &str = "ai.model";
const PREF_OLLAMA_MODEL: &str = "ai.ollama_model";
const PREF_URL: &str = "ai.ollama_url";
const PREF_MODE: &str = "ai.mode";
const PREF_BARS: &str = "ai.bars";

/// Focus: the prompt, the model, then the key (Claude) or the server's address (Ollama). Apple's model has only the
/// prompt.
pub const F_PROMPT: u8 = 0;
pub const F_MODEL: u8 = 1;
pub const F_THIRD: u8 = 2;

/// Segment rows of the form (`FHit::Seg(row, i)`).
pub const SEG_MODE: u8 = 0;
pub const SEG_PROVIDER: u8 = 1;
pub const SEG_BARS: u8 = 2;
pub const SEG_PRESET: u8 = 3;
pub const SEG_TASK: u8 = 4;

/// What the assistant is asked for: notes, or words.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Task {
    /// Notes, into a new pattern after a preview.
    Create,
    /// An analysis of the open project.
    Analyze,
    /// How to do something in the app.
    Ask,
}

impl Task {
    pub const ALL: [Task; 3] = [Task::Create, Task::Analyze, Task::Ask];

    pub fn label(self) -> &'static str {
        match self {
            Task::Create => "Créer",
            Task::Analyze => "Analyser mon projet",
            Task::Ask => "Poser une question",
        }
    }

    /// The question's topic: none for notes.
    pub fn topic(self) -> Option<os_ai::ask::Topic> {
        match self {
            Task::Create => None,
            Task::Analyze => Some(os_ai::ask::Topic::Analyze),
            Task::Ask => Some(os_ai::ask::Topic::Howto),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provider {
    Apple,
    Claude,
    Ollama,
}

impl Provider {
    pub const ALL: [Provider; 3] = [Provider::Apple, Provider::Claude, Provider::Ollama];

    pub fn label(self) -> &'static str {
        match self {
            Provider::Apple => "Apple (local)",
            Provider::Claude => "Claude (API)",
            Provider::Ollama => "Ollama (local)",
        }
    }

    fn id(self) -> &'static str {
        match self {
            Provider::Apple => "apple",
            Provider::Claude => "claude",
            Provider::Ollama => "ollama",
        }
    }

    /// The provider a new form starts on: the one last used, except Claude without a key; otherwise Apple's model
    /// on a Mac (free, offline, no key), Claude elsewhere.
    fn initial(pref: Option<&str>, key_stored: bool) -> Provider {
        match pref {
            Some("ollama") => Provider::Ollama,
            Some("claude") if key_stored => Provider::Claude,
            Some("claude") | Some("apple") | None if cfg!(target_os = "macos") => Provider::Apple,
            Some("apple") => Provider::Apple,
            _ => Provider::Claude,
        }
    }

    /// The model the form shows for this provider (Apple's is fixed).
    fn model(self) -> String {
        match self {
            Provider::Apple => String::new(),
            Provider::Claude => crate::prefs::text(PREF_MODEL).unwrap_or_else(|| os_ai::claude::DEFAULT_MODEL.into()),
            Provider::Ollama => crate::prefs::text(PREF_OLLAMA_MODEL).unwrap_or_else(|| os_ai::ollama::DEFAULT_MODEL.into()),
        }
    }

    /// How many fields the form has with this provider (Tab cycles through them).
    pub fn fields(self) -> u8 {
        if self == Provider::Apple { 1 } else { 3 }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct AiForm {
    pub task: Task,
    pub prompt: Field,
    pub mode: Mode,
    pub provider: Provider,
    pub model: Field,
    /// A new Claude key typed in; saved to the Keychain at the next generation, then cleared.
    pub key: Field,
    /// Whether the Keychain (or `ANTHROPIC_API_KEY`) already holds a key.
    pub stored: bool,
    pub url: Field,
    pub bars: u8,
    pub focus: u8,
    /// A generation is running.
    pub busy: bool,
    pub preview: Option<Generated>,
    /// The last answer in words (Analyser, Question).
    pub answer: Option<String>,
    pub error: Option<String>,
}

fn field(s: &str) -> Field {
    let mut f = Field::default();
    f.set(s);
    f
}

impl AiForm {
    fn new() -> AiForm {
        let stored = os_ai::keychain::stored();
        let provider = Provider::initial(crate::prefs::text(PREF_PROVIDER).as_deref(), stored);
        let model = provider.model();
        let mode = crate::prefs::text(PREF_MODE).and_then(|m| Mode::ALL.iter().copied().find(|x| format!("{x:?}") == m)).unwrap_or(Mode::Beat);
        let bars = crate::prefs::text(PREF_BARS).and_then(|b| b.parse().ok()).filter(|b| BARS.contains(b)).unwrap_or(4);
        AiForm {
            task: Task::Create,
            prompt: Field::default(),
            mode,
            provider,
            model: field(&model),
            key: Field::default(),
            stored,
            url: field(&crate::prefs::text(PREF_URL).unwrap_or_else(|| os_ai::ollama::DEFAULT_URL.into())),
            bars,
            focus: F_PROMPT,
            busy: false,
            preview: None,
            answer: None,
            error: None,
        }
    }

    /// The field focus `k` names.
    pub fn field_mut(&mut self, k: u8) -> &mut Field {
        match (k, self.provider) {
            (_, Provider::Apple) => &mut self.prompt,
            (F_MODEL, _) => &mut self.model,
            (F_THIRD, Provider::Claude) => &mut self.key,
            (F_THIRD, Provider::Ollama) => &mut self.url,
            _ => &mut self.prompt,
        }
    }

    fn set_provider(&mut self, p: Provider) {
        if p == self.provider {
            return;
        }
        self.provider = p;
        self.model.set(&p.model());
        if self.focus >= p.fields() {
            self.focus = F_PROMPT;
        }
    }

    /// What Main does now: generate, insert what came back, or ask.
    pub fn main_label(&self) -> &'static str {
        match self.task {
            _ if self.busy && self.task == Task::Create => "Génération…",
            _ if self.busy => "Réflexion…",
            Task::Create if self.preview.is_some() => "Insérer",
            Task::Create => "Générer",
            Task::Analyze => "Analyser",
            Task::Ask => "Demander",
        }
    }

    fn set_task(&mut self, t: Task) {
        if t != self.task {
            self.task = t;
            self.preview = None;
            self.answer = None;
            self.error = None;
        }
    }
}

/// The key field as painted: one bullet per character, caret and selection kept, so the key never shows.
pub fn masked_field(f: &Field) -> Field {
    Field { text: "•".repeat(f.len()), caret: f.caret, all: f.all }
}

/// The model `provider` names, ready to ask (on the worker thread: the key is read from the Keychain there).
fn build(provider: Provider, model: &str, url: &str) -> Result<Box<dyn MusicAiProvider>, String> {
    match provider {
        Provider::Apple => Ok(Box::new(os_ai::apple::AppleProvider::new())),
        Provider::Claude => os_ai::keychain::load()
            .map(|key| Box::new(os_ai::claude::ClaudeProvider::new(model, key)) as Box<dyn MusicAiProvider>)
            .ok_or_else(|| "Aucune clé API Anthropic dans le Trousseau.".to_string()),
        Provider::Ollama => Ok(Box::new(os_ai::ollama::OllamaProvider::new(url, model))),
    }
}

/// The running generation, if any.
#[derive(Default)]
pub struct AiJob {
    rx: Option<Receiver<Result<Generated, String>>>,
    /// A running question: its answer, and what to fall back on without one.
    ask_rx: Option<Receiver<Result<String, String>>>,
    asked: Option<(os_ai::ask::Topic, String)>,
    /// What the running (or last) request's words asked for: its tempo is applied and its sound loaded on insertion.
    intent: Option<os_ai::intent::Intent>,
}

impl AiJob {
    /// A request (a generation or a question) is running.
    pub fn busy(&self) -> bool {
        self.rx.is_some() || self.ask_rx.is_some()
    }
}

fn top(app: &mut App) -> Option<&mut AiForm> {
    match &mut app.state.dialogs.last_mut()?.body {
        Body::Project(Form::Ai(f)) => Some(f),
        _ => None,
    }
}

/// The current pattern's notes as tracks, each channel's role read from its name (a channel no role names counts as a
/// melody), in 16th-note steps.
pub fn context(s: &State) -> Vec<Track> {
    let p = &s.session.project;
    let Some(pat) = p.pattern(s.pattern()) else { return Vec::new() };
    let step = crate::edit::playlist::ppq(&s.session) as f32 / 4.0;
    let mut tracks: Vec<Track> = Vec::new();
    for n in &pat.notes {
        let name = p.channels.iter().find(|c| c.index == n.channel).and_then(|c| c.name.as_deref()).unwrap_or("");
        let role = Role::from_name(name).unwrap_or(Role::Melody);
        let note = os_ai::Note {
            start: n.position as f32 / step,
            length: (n.length as f32 / step).max(0.25),
            key: n.key.min(127) as u8,
            velocity: n.velocity.clamp(1, 127),
        };
        match tracks.iter_mut().find(|t| t.role == role) {
            Some(t) => t.notes.push(note),
            None => tracks.push(Track { role, notes: vec![note] }),
        }
    }
    tracks
}

/// The channel generated notes for `role` go to: the first whose name is the role's (any case).
fn channel_for(s: &State, role: Role) -> Option<u32> {
    let want = role.channel_name();
    s.session.project.channels.iter().find(|c| c.name.as_deref().is_some_and(|n| n.eq_ignore_ascii_case(want))).map(|c| c.id.0)
}

/// The Lemon Trio factory preset a new channel for `role` loads (`timbre`, the sound the request named, for the
/// melodic parts), so what was generated sounds at once: the app bundles no drum samples, and Trio has drum presets.
pub fn trio_preset(role: Role, timbre: Option<os_ai::intent::Timbre>) -> &'static str {
    match role {
        Role::Kick => "Drums/Kick",
        Role::Snare => "Drums/Snare",
        Role::Hat => "Drums/Closed hi-hat",
        Role::Clap => "Drums/Clap",
        Role::Perc => "Drums/Log drum",
        Role::Bass => "Bass/Synth bass",
        Role::Sub808 => "Bass/Pure bass",
        Role::Chords => timbre.map_or("Keys and bells/Digital keys", |t| t.trio_preset()),
        Role::Melody => timbre.map_or("Synths/Smooth synth", |t| t.trio_preset()),
        Role::Lead => timbre.map_or("Leads/Trance lead", |t| t.trio_preset()),
    }
}

/// MIDI velocity (0-127) to the note's (0-128, 100 by default).
fn velocity(v: u8) -> u8 {
    ((u16::from(v.min(127)) * 128 + 63) / 127) as u8
}

impl App {
    /// Cmd+I: the assistant's form.
    pub fn open_ai_form(&mut self) {
        self.show_form(Body::Project(Form::Ai(Box::new(AiForm::new()))));
    }

    pub fn ai_form_click(&mut self, h: FHit) -> Option<Reply> {
        let f = top(self)?;
        match h {
            FHit::Field(k) => f.focus = k.min(f.provider.fields() - 1),
            FHit::Seg(SEG_TASK, i) if !f.busy => {
                if let Some(&t) = Task::ALL.get(usize::from(i)) {
                    f.set_task(t);
                }
            }
            FHit::Seg(SEG_MODE, i) if !f.busy => {
                if let Some(&m) = Mode::ALL.get(usize::from(i)) {
                    f.mode = m;
                }
            }
            FHit::Seg(SEG_PROVIDER, i) if !f.busy => {
                if let Some(&p) = Provider::ALL.get(usize::from(i)) {
                    f.set_provider(p);
                }
            }
            FHit::Seg(SEG_BARS, i) if !f.busy => {
                if let Some(&b) = BARS.get(usize::from(i)) {
                    f.bars = b;
                }
            }
            FHit::Seg(SEG_PRESET, i) if !f.busy && f.provider == Provider::Claude => {
                if let Some(m) = os_ai::claude::MODELS.get(usize::from(i)) {
                    f.model.set(m);
                }
            }
            // Forget the stored key.
            FHit::Skip if !f.busy => match os_ai::keychain::forget() {
                Ok(()) => {
                    f.stored = os_ai::keychain::stored();
                    f.error = None;
                }
                Err(e) => f.error = Some(e),
            },
            // Drop the preview: back to Générer.
            FHit::Auto if !f.busy => {
                f.preview = None;
                f.answer = None;
            }
            FHit::Main if f.busy => {}
            FHit::Main if f.task == Task::Create && f.preview.is_some() => return Some(Reply::Button(Answer::Ok)),
            FHit::Main => {
                let f = f.clone();
                self.ai_start(&f);
            }
            _ => {}
        }
        self.invalidate();
        None
    }

    /// Keys on the form: Esc closes it (dropping a running generation's answer), Enter does what Main does, Tab moves
    /// between the fields, the rest goes to the focused field.
    pub fn ai_form_key(&mut self, key: &Key, ctrl: bool, alt: bool) -> Option<Reply> {
        let f = top(self)?;
        match key {
            Key::Named(NamedKey::Escape) => return Some(Reply::Button(Answer::Cancel)),
            Key::Named(NamedKey::Enter) => return self.ai_form_click(FHit::Main),
            Key::Named(NamedKey::Tab) => {
                f.focus = (f.focus + 1) % f.provider.fields();
                let k = f.focus;
                f.field_mut(k).select_all();
            }
            _ if f.busy => return None,
            _ => {
                let k = f.focus;
                if !f.field_mut(k).key(key, ctrl, alt) {
                    return None;
                }
            }
        }
        self.invalidate();
        None
    }

    /// The form closed: Insérer puts the preview into a new pattern; anything else drops it (and a running
    /// generation's answer).
    pub fn ai_form_closed(&mut self, f: AiForm, reply: Reply) {
        self.ai.rx = None;
        self.ai.ask_rx = None;
        self.ai.asked = None;
        if reply == Reply::Button(Answer::Ok)
            && f.task == Task::Create
            && let Some(g) = &f.preview
        {
            self.ai_insert(g);
        }
    }

    /// Starts a generation for form `f` (a copy of the open one), on a thread of its own.
    fn ai_start(&mut self, f: &AiForm) {
        crate::prefs::set_text(PREF_PROVIDER, f.provider.id());
        match f.provider {
            Provider::Apple => {}
            Provider::Claude => crate::prefs::set_text(PREF_MODEL, f.model.text.trim()),
            Provider::Ollama => crate::prefs::set_text(PREF_OLLAMA_MODEL, f.model.text.trim()),
        }
        if f.task == Task::Create {
            crate::prefs::set_text(PREF_MODE, &format!("{:?}", f.mode));
            crate::prefs::set_text(PREF_BARS, &f.bars.to_string());
        }
        if f.provider == Provider::Ollama {
            crate::prefs::set_text(PREF_URL, f.url.text.trim());
        }
        let fail = |app: &mut App, e: String| {
            if let Some(t) = top(app) {
                t.error = Some(e);
            }
        };
        let typed = f.key.text.trim().to_string();
        if f.provider == Provider::Claude && !typed.is_empty() {
            if let Err(e) = os_ai::keychain::save(&typed) {
                return fail(self, e);
            }
            if let Some(t) = top(self) {
                t.key = Field::default();
                t.stored = true;
            }
        } else if f.provider == Provider::Claude && !f.stored {
            return fail(self, "Entrez une clé API Anthropic (elle sera gardée dans le Trousseau macOS).".into());
        }
        if let Some(topic) = f.task.topic() {
            return self.ai_ask(f, topic);
        }
        // What the words ask for wins over the form: « une mélodie ... à 120 BPM sur 8 mesures » sets the mode, the
        // tempo and the length, and the form shows the mode and length used.
        let prompt = f.prompt.text.trim().to_string();
        let wants = os_ai::intent::read(&prompt);
        let mode = wants.mode.unwrap_or(f.mode);
        let bars = wants.bars.map_or(f.bars, |b| b.clamp(1, os_ai::MAX_BARS));
        let tempo = wants.tempo.unwrap_or(self.state.tempo() as f32);
        if let Some(t) = top(self) {
            t.mode = mode;
            if BARS.contains(&bars) {
                t.bars = bars;
            }
        }
        let context = if mode.needs_context() { context(&self.state) } else { Vec::new() };
        if mode.needs_context() && context.is_empty() {
            return fail(self, format!("« {} » part du pattern courant, qui est vide.", mode.label()));
        }
        let req = Request { mode, prompt, bars, tempo, context };
        let (provider, model, url) = (f.provider, f.model.text.trim().to_string(), f.url.text.trim().to_string());
        let (tx, rx) = mpsc::channel();
        let spawned = std::thread::Builder::new().name("glstudio-ai".into()).spawn(move || {
            let _ = tx.send(build(provider, &model, &url).and_then(|p| p.generate(&req)));
            crate::wake_ui();
        });
        if let Err(e) = spawned {
            return fail(self, e.to_string());
        }
        self.ai.rx = Some(rx);
        self.ai.intent = Some(wants);
        if let Some(t) = top(self) {
            t.busy = true;
            t.error = None;
            t.preview = None;
        }
    }

    /// Asks `topic` for form `f` on a thread of its own: the app gathers the facts (the project's content, or the guide
    /// entries the words match) and the model only puts them into words.
    fn ai_ask(&mut self, f: &AiForm, topic: os_ai::ask::Topic) {
        let text = f.prompt.text.trim().to_string();
        let facts = match topic {
            os_ai::ask::Topic::Analyze => crate::ai_guide::analyze_facts(&self.state),
            os_ai::ask::Topic::Howto if text.is_empty() => {
                if let Some(t) = top(self) {
                    t.error = Some("Écrivez votre question dans « Demande » (ex. « comment ajouter un effet ? »).".into());
                }
                return;
            }
            os_ai::ask::Topic::Howto => crate::ai_guide::howto_facts(&text),
        };
        let q = os_ai::ask::Question { topic, text: text.clone(), facts };
        let (provider, model, url) = (f.provider, f.model.text.trim().to_string(), f.url.text.trim().to_string());
        let (tx, rx) = mpsc::channel();
        let spawned = std::thread::Builder::new().name("glstudio-ai-ask".into()).spawn(move || {
            let _ = tx.send(build(provider, &model, &url).and_then(|p| p.ask(&q)));
            crate::wake_ui();
        });
        if let Err(e) = spawned {
            if let Some(t) = top(self) {
                t.error = Some(e.to_string());
            }
            return;
        }
        self.ai.ask_rx = Some(rx);
        self.ai.asked = Some((topic, text));
        if let Some(t) = top(self) {
            t.busy = true;
            t.error = None;
            t.answer = None;
        }
    }

    /// Each UI tick: a finished generation's answer, into the form if it is still open.
    pub fn ai_tick(&mut self) {
        self.ai_answer_tick();
        let Some(rx) = &self.ai.rx else { return };
        let r = match rx.try_recv() {
            Ok(r) => r,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Err("La génération s'est interrompue.".into()),
        };
        self.ai.rx = None;
        if let Some(f) = top(self) {
            f.busy = false;
            match r {
                Ok(g) if g.note_count() == 0 => f.error = Some("La réponse ne contient aucune note.".into()),
                Ok(g) => f.preview = Some(g),
                Err(e) => f.error = Some(e),
            }
            self.invalidate();
        }
    }

    /// A finished question's answer; without one (no model, no network, an error), what the app knows itself, said
    /// to come from the app.
    fn ai_answer_tick(&mut self) {
        let Some(rx) = &self.ai.ask_rx else { return };
        let r = match rx.try_recv() {
            Ok(r) => r,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Err("la demande s'est interrompue".into()),
        };
        self.ai.ask_rx = None;
        let (topic, text) = self.ai.asked.take().unwrap_or((os_ai::ask::Topic::Analyze, String::new()));
        let answer = match r {
            Ok(a) if !a.trim().is_empty() => a.trim().to_string(),
            Ok(_) => crate::ai_guide::local_answer(topic, &text, &self.state, "réponse vide"),
            Err(e) => crate::ai_guide::local_answer(topic, &text, &self.state, e.trim_end_matches('.')),
        };
        if let Some(f) = top(self) {
            f.busy = false;
            f.answer = Some(answer);
            self.invalidate();
        }
    }

    /// `g` into the first empty pattern, each role's notes on the channel named after it (made when missing: a Lemon
    /// Trio that loads the role's factory preset, [`trio_preset`]), at the tempo the request named: one undo step.
    fn ai_insert(&mut self, g: &Generated) {
        use crate::control::command::{Command, NoteIn};
        let wants = self.ai.intent.take().unwrap_or_default();
        let s = &mut self.state;
        crate::mixer::track_ids(s);
        crate::control_ui::settle_ids(s);
        // The lowest number no pattern has (an existing empty one would refuse AddPattern).
        let max = crate::edit::patterns::MAX;
        let Some(n) = (1..=max).find(|&n| s.session.project.pattern(n).is_none()) else {
            s.message = Some(format!("Plus de place : les {max} patterns sont pris."));
            return self.invalidate();
        };
        let mut roles: Vec<Role> = Vec::new();
        for t in g.tracks.iter().filter(|t| !t.notes.is_empty()) {
            if !roles.contains(&t.role) {
                roles.push(t.role);
            }
        }
        let mut first: Vec<Command> = roles
            .iter()
            .filter(|r| channel_for(s, **r).is_none())
            .map(|r| Command::AddChannel {
                name: Some(r.channel_name().into()),
                plugin: Some(crate::osc3::LEMON_TRIO.into()),
                sample: None,
                track: None,
                kind: None,
                color: None,
                target: None,
                points: Vec::new(),
                children: Vec::new(),
                state: None,
            })
            .collect();
        let made: Vec<Role> = roles.iter().copied().filter(|r| channel_for(s, *r).is_none()).collect();
        let tempo = wants.tempo.map(|t| t.clamp(10.0, 522.0)).filter(|t| (*t - s.tempo() as f32).abs() > 0.01);
        if let Some(bpm) = tempo {
            first.push(Command::SetTempo { bpm: f64::from(bpm) });
        }
        first.push(Command::AddPattern { name: Some(g.name.clone()), color: None, number: Some(n) });
        let then = |s: &State, _: &[serde_json::Value]| {
            let Some(pat) = s.session.project.pattern(n) else { return Vec::new() };
            let step = crate::edit::playlist::ppq(&s.session) as f32 / 4.0;
            let mut notes = Vec::new();
            for t in &g.tracks {
                let Some(channel) = channel_for(s, t.role) else { continue };
                for x in &t.notes {
                    notes.push(NoteIn {
                        channel,
                        position: (x.start.max(0.0) * step).round() as u32,
                        length: ((x.length * step).round() as u32).max(1),
                        key: u16::from(x.key.min(127)),
                        velocity: Some(velocity(x.velocity)),
                        pan: None,
                        fine_pitch: None,
                        release: None,
                        mod_x: None,
                        mod_y: None,
                        repeat: None,
                        slide: None,
                        muted: None,
                        color: None,
                        porta: None,
                        raw: None,
                        id: None,
                    });
                }
            }
            notes.sort_by_key(|x| x.position);
            vec![Command::AddNotes { pattern: pat.id.0, notes }]
        };
        if let Err(e) = crate::control_ui::command_then(s, STEP, first, then) {
            s.message = Some(e);
            return self.invalidate();
        }
        // Each new channel loads its sound once its Trio is hosted (no undo step of its own), keeping its name.
        let presets = crate::presets::factory(&s.session.settings, crate::osc3::LEMON_TRIO);
        for r in &made {
            let want = r.channel_name();
            let row = s.session.project.channels.iter().position(|c| c.name.as_deref().is_some_and(|n| n.eq_ignore_ascii_case(want)));
            let preset = presets.iter().find(|p| p.name == trio_preset(*r, wants.timbre));
            if let (Some(row), Some(p)) = (row, preset) {
                s.session.plugins.preset_waits.push((row, p.path.clone(), std::time::Instant::now()));
                s.session.plugins.preset_keep_names.push(row);
            }
        }
        s.set_pattern(n);
        s.session.dirty = true;
        crate::rack::autosize(s);
        let at = tempo.map(|t| format!(", {t:.0} BPM")).unwrap_or_default();
        s.message = Some(format!("« {} » inséré dans le pattern {n} ({} notes{at}, Cmd+Z pour annuler)", g.name, g.note_count()));
        self.invalidate();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> App {
        let mut app = App::new(None);
        app.state.session.project = crate::locked::Locked::new(crate::projects::test_project());
        app
    }

    /// TOOLS ▸ Assistant IA... opens the same form as Cmd+I.
    #[test]
    fn the_tools_menu_opens_the_form() {
        use crate::views::menus::{AI_LABEL, TOOLS_MENU, item_at, works};
        let mut app = app();
        let at = (0..80).find(|&i| item_at(TOOLS_MENU, i).is_some_and(|it| it.label == AI_LABEL)).expect("TOOLS ▸ AI assistant");
        assert!(works(TOOLS_MENU, item_at(TOOLS_MENU, at).unwrap()));
        app.menu_item(TOOLS_MENU, at);
        assert!(top(&mut app).is_some());
    }

    /// The task row switches what Main does, and forgets what the other task brought back; Main never inserts a
    /// preview outside Créer.
    #[test]
    fn the_task_row_switches_what_main_does() {
        let mut app = app();
        app.key(&Key::Character("i".into()), true, false);
        assert_eq!(top(&mut app).unwrap().main_label(), "Générer");
        top(&mut app).unwrap().answer = Some("vieille réponse".into());
        app.ai_form_click(FHit::Seg(SEG_TASK, 1));
        let f = top(&mut app).unwrap();
        assert_eq!((f.task, f.main_label(), f.answer.is_none()), (Task::Analyze, "Analyser", true));
        app.ai_form_click(FHit::Seg(SEG_TASK, 2));
        assert_eq!(top(&mut app).unwrap().main_label(), "Demander");
        // An empty question is not sent.
        assert_eq!(app.ai_form_click(FHit::Main), None);
        let f = top(&mut app).unwrap();
        assert!(!f.busy && f.error.as_deref().is_some_and(|e| e.contains("question")));
        f.busy = true;
        assert_eq!(f.main_label(), "Réflexion…");
    }

    /// Without the model's answer, the window says so and gives what the app knows itself, from the project.
    #[test]
    fn a_failed_question_falls_back_on_what_the_app_knows() {
        let mut app = app();
        app.key(&Key::Character("i".into()), true, false);
        app.ai_form_click(FHit::Seg(SEG_TASK, 1));
        top(&mut app).unwrap().busy = true;
        let (tx, rx) = mpsc::channel();
        app.ai.ask_rx = Some(rx);
        app.ai.asked = Some((os_ai::ask::Topic::Analyze, String::new()));
        app.ai_tick();
        assert!(top(&mut app).unwrap().busy, "nothing yet: still waiting");
        tx.send(Err("Apple Intelligence n'est pas disponible.".into())).unwrap();
        app.ai_tick();
        let f = top(&mut app).unwrap();
        assert!(!f.busy);
        let a = f.answer.as_deref().unwrap();
        assert!(a.starts_with("Pas de réponse de l'IA (Apple Intelligence n'est pas disponible)"), "{a}");
        assert!(a.contains("BPM"), "{a}");
        assert!(app.ai.ask_rx.is_none());
    }

    /// Cmd+I opens the form; Insérer puts a beat into a new pattern on channels named after its roles, one undo step.
    #[test]
    fn cmd_i_opens_the_form_and_an_insert_is_one_undo_step() {
        let mut app = app();
        app.key(&Key::Character("i".into()), true, false);
        assert!(top(&mut app).is_some());
        let patterns = app.state.session.project.patterns.len();
        let channels = app.state.session.project.channels.len();
        let note = |start: f32, key: u8| os_ai::Note { start, length: 1.0, key, velocity: 100 };
        let g = Generated {
            name: "Test beat".into(),
            tracks: vec![
                Track { role: Role::Kick, notes: vec![note(0.0, 36), note(8.0, 36)] },
                Track { role: Role::Bass, notes: vec![note(0.0, 33)] },
            ],
        };
        let mut f = AiForm::new();
        f.preview = Some(g);
        app.state.dialogs.pop();
        app.ai_form_closed(f, Reply::Button(Answer::Ok));
        let p = &app.state.session.project;
        assert_eq!(p.patterns.len(), patterns + 1);
        assert_eq!(p.channels.len(), channels + 1, "Kick is there already: only Bass is added");
        let pat = p.pattern(app.state.pattern()).expect("the new pattern is current");
        assert_eq!(pat.name.as_deref(), Some("Test beat"));
        assert_eq!(pat.notes.len(), 3);
        let step = crate::edit::playlist::ppq(&app.state.session) / 4;
        assert!(pat.notes.iter().any(|n| n.position == 8 * step && n.key == 36));
        assert!(crate::history_ui::undo(&mut app.state).is_some());
        assert_eq!(app.state.session.project.patterns.len(), patterns);
        assert_eq!(app.state.session.project.channels.len(), channels);
    }

    /// « ... à 120 BPM avec des accords de piano »: the tempo changes in the same undo step, and each new channel is a
    /// Lemon Trio waiting for its sound (piano keys for the chords, a Trio drum preset for the snare), keeping its name.
    #[test]
    fn the_request_sets_the_tempo_and_each_new_channel_its_sound() {
        let mut app = app();
        let before = app.state.tempo();
        let channels = app.state.session.project.channels.len();
        app.ai.intent = Some(os_ai::intent::read("Crée-moi une mélodie mélancolique à 120 BPM avec des accords de piano"));
        let note = |start: f32, key: u8| os_ai::Note { start, length: 4.0, key, velocity: 90 };
        let g = Generated {
            name: "Mélancolie".into(),
            tracks: vec![
                Track { role: Role::Chords, notes: vec![note(0.0, 57), note(0.0, 60), note(0.0, 64)] },
                Track { role: Role::Melody, notes: vec![note(0.0, 69)] },
                Track { role: Role::Snare, notes: vec![note(4.0, 38)] },
            ],
        };
        app.state.session.plugins.preset_waits.clear();
        app.ai_insert(&g);
        assert!((app.state.tempo() - 120.0).abs() < 0.01, "tempo {}", app.state.tempo());
        let p = &app.state.session.project;
        let row = |name: &str| p.channels.iter().position(|c| c.name.as_deref() == Some(name));
        let made: Vec<usize> = ["Chords", "Melody"].iter().filter_map(|n| row(n)).filter(|r| *r >= channels).collect();
        assert_eq!(made.len(), 2, "Chords and Melody are new");
        for r in &made {
            assert_eq!(p.channels[*r].plugin.as_deref(), Some(crate::osc3::FILE_NAME));
        }
        let waits = &app.state.session.plugins.preset_waits;
        let wait = |r: usize| waits.iter().find(|w| w.0 == r).map(|w| w.1.file_stem().unwrap().to_string_lossy().into_owned());
        assert_eq!(wait(row("Chords").unwrap()).as_deref(), Some("Digital keys"), "piano");
        assert_eq!(wait(row("Melody").unwrap()).as_deref(), Some("Digital keys"), "the named sound for the melody too");
        if let Some(snare) = row("Snare").filter(|r| *r >= channels) {
            assert_eq!(p.channels[snare].plugin.as_deref(), Some(crate::osc3::FILE_NAME), "drums are Trio presets");
            assert_eq!(wait(snare).as_deref(), Some("Snare"));
        }
        assert!(made.iter().all(|r| app.state.session.plugins.preset_keep_names.contains(r)));
        assert!(app.state.message.as_deref().is_some_and(|m| m.contains("120 BPM")));
        assert!(crate::history_ui::undo(&mut app.state).is_some());
        assert!((app.state.tempo() - before).abs() < 0.01, "one undo step brings the tempo back");
        assert_eq!(app.state.session.project.channels.len(), channels);
    }

    #[test]
    fn trio_presets_exist_for_every_role_and_sound() {
        use os_ai::intent::Timbre;
        let names: Vec<String> = crate::presets::factory(&crate::settings_file::store(), crate::osc3::LEMON_TRIO).into_iter().map(|p| p.name).collect();
        let roles = [Role::Kick, Role::Snare, Role::Hat, Role::Clap, Role::Perc, Role::Bass, Role::Sub808, Role::Chords, Role::Melody, Role::Lead];
        let timbres = [None, Some(Timbre::Piano), Some(Timbre::Organ), Some(Timbre::Bell), Some(Timbre::Strings), Some(Timbre::Pad), Some(Timbre::Lead), Some(Timbre::Pluck)];
        for r in roles {
            for t in timbres {
                let want = trio_preset(r, t);
                assert!(names.iter().any(|n| n == want), "{want} is not a Lemon Trio factory preset");
            }
        }
    }

    #[test]
    fn velocity_maps_the_midi_range_onto_the_notes() {
        assert_eq!(velocity(0), 0);
        assert_eq!(velocity(127), 128);
        assert_eq!(velocity(100), 101);
        assert_eq!(velocity(200), 128);
    }

    #[test]
    fn tab_order_reaches_the_provider_field() {
        let mut f = AiForm {
            task: Task::Create,
            prompt: field("trap"),
            mode: Mode::Beat,
            provider: Provider::Claude,
            model: field("m"),
            key: field("k"),
            stored: false,
            url: field("u"),
            bars: 4,
            focus: 0,
            busy: false,
            preview: None,
            answer: None,
            error: None,
        };
        assert_eq!(f.field_mut(F_THIRD).text, "k");
        f.provider = Provider::Ollama;
        assert_eq!(f.field_mut(F_THIRD).text, "u");
        assert_eq!(f.field_mut(F_PROMPT).text, "trap");
        assert_eq!(f.main_label(), "Générer");
        // Apple's model has only the prompt: switching to it brings the focus back there.
        f.focus = F_THIRD;
        f.set_provider(Provider::Apple);
        assert_eq!(f.focus, F_PROMPT);
        assert_eq!(f.field_mut(F_THIRD).text, "trap");
        assert_eq!(f.provider.fields(), 1);
    }

    #[test]
    fn apple_is_the_default_unless_another_provider_can_run() {
        assert_eq!(Provider::initial(Some("ollama"), false), Provider::Ollama);
        assert_eq!(Provider::initial(Some("claude"), true), Provider::Claude);
        assert_eq!(Provider::initial(Some("apple"), true), Provider::Apple);
        let fallback = if cfg!(target_os = "macos") { Provider::Apple } else { Provider::Claude };
        assert_eq!(Provider::initial(None, false), fallback);
        assert_eq!(Provider::initial(Some("claude"), false), fallback);
    }
}
