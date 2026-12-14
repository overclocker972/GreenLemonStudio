// Copyright (C) 2026 ItsAlphaNeon
// Copyright (C) 2026 overclocker972
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! The AI assistant's form (GreenLemonStudio, `crate::ai_ui::AiForm`), painted in the dialogs' frame: the task, the
//! prompt, the mode and the length (to create notes), the provider with its model and key (or server; Apple's model
//! needs neither), the last error, a mini piano roll of what came back or the answer in words, then Effacer and the
//! main button.

use os_ai::{Generated, Mode, Role};
use os_ui::{kit, Color, Font, Rect};

use super::dialog::{button, field, frame, hit, place, BTN_H, BTN_W};
use super::project_forms::label;
use crate::ai_ui::{self as ai, AiForm, Provider, Task};
use crate::app::{Action, State, Ui};
use crate::dialog::{DHit, Modal};
use crate::project_forms::FHit;

pub const W: f32 = 620.0;
const TOP: f32 = 38.0;
const ROW: f32 = 30.0;
const LABEL_W: f32 = 104.0;
const PREVIEW_H: f32 = 170.0;

/// The rows only creating notes needs (the mode's two, the length): the answer's area takes their place otherwise.
const CREATE_ROWS: f32 = 3.0 * ROW;

/// The form's height.
pub fn height() -> f32 {
    TOP + 8.0 * ROW + 24.0 + PREVIEW_H + 16.0 + BTN_H + 12.0
}

/// A colour per role, for the preview.
fn role_color(r: Role) -> Color {
    const HUES: [u32; 10] = [0xf4c2d7, 0xf7a94c, 0xe8e070, 0xb98aa6, 0xd0a080, 0x6cc0e0, 0x4a8ee4, 0x9bc58a, 0xa8e44a, 0xf08a90];
    let i = Role::ALL.iter().position(|x| *x == r).unwrap_or(0);
    Color::rgb(HUES[i % HUES.len()])
}

/// Paints form `f` of dialog `m`.
pub fn paint(ui: &mut Ui, s: &State, m: &Modal, f: &AiForm) {
    let r = place(s, m, W, height());
    frame(ui, r, ai::TITLE);
    let t = ui.t;
    let font = Font::new(13);
    let lh = ui.c.line_height(font);
    let x0 = r.x + 14.0;
    let cx = x0 + LABEL_W;
    let right = r.right() - 14.0;
    let mut y = r.y + TOP;
    let text_y = |y: f32| (y + 11.0 - lh / 2.0).round();

    // The task.
    label(ui, x0, text_y(y), "Tâche", true);
    let labels: Vec<&str> = Task::ALL.iter().map(|t| t.label()).collect();
    let chosen = Task::ALL.iter().position(|t| *t == f.task).map(|p| p as u8);
    segs(ui, Rect::new(cx, y, right - cx, 22.0), ai::SEG_TASK, 0, &labels, chosen, f.busy, "Créer des notes, faire analyser le projet, ou demander comment faire quelque chose");
    y += ROW;

    // The prompt.
    label(ui, x0, text_y(y), if f.task == Task::Ask { "Question" } else { "Demande" }, true);
    let b = Rect::new(cx, y - 1.0, right - cx, 24.0);
    let placeholder = match f.task {
        Task::Create => "Style, tonalité, ambiance… (ex. « mélodie mélancolique à 120 BPM avec des accords de piano »)",
        Task::Analyze => "Facultatif : ce qui vous intéresse (ex. « le mixage », « la structure »)",
        Task::Ask => "Ex. « comment ajouter un effet sur une piste ? »",
    };
    field(ui, b, &f.prompt, f.focus == ai::F_PROMPT, DHit::Form(FHit::Field(ai::F_PROMPT)), placeholder);
    y += ROW + 2.0;

    if f.task == Task::Create {
        y = create_settings(ui, f, x0, cx, right, y);
    }

    // The provider.
    label(ui, x0, text_y(y), "Fournisseur", true);
    let labels: Vec<&str> = Provider::ALL.iter().map(|p| p.label()).collect();
    let chosen = Provider::ALL.iter().position(|p| *p == f.provider).map(|p| p as u8);
    segs(ui, Rect::new(cx, y, 420.0, 22.0), ai::SEG_PROVIDER, 0, &labels, chosen, f.busy, "Apple Intelligence (sur le Mac, gratuit), Claude (en ligne, clé API) ou un modèle servi par Ollama");
    y += ROW;

    if f.provider == Provider::Apple {
        // Nothing to set: two lines on what it is instead of the model and key rows.
        label(ui, x0, text_y(y), "Modèle", true);
        ui.c.text_clip(font, cx, text_y(y), right - cx, t.text_dim, "Le modèle d'Apple Intelligence, sur ce Mac : gratuit, hors ligne, sans clé.");
        y += ROW;
        ui.c.text_clip(font, cx, text_y(y), right - cx, t.text_faint, "macOS 26 ou plus récent, Apple silicon, Apple Intelligence activée dans les Réglages.");
        y += ROW;
    } else {
        model_and_key(ui, f, x0, cx, right, y);
        y += 2.0 * ROW;
    }

    after_settings(ui, r, f, x0, right, y);
}

/// The mode (two rows) and the length, from `y`; returns the `y` below them.
fn create_settings(ui: &mut Ui, f: &AiForm, x0: f32, cx: f32, right: f32, mut y: f32) -> f32 {
    let font = Font::new(13);
    let lh = ui.c.line_height(font);
    let text_y = |y: f32| (y + 11.0 - lh / 2.0).round();

    // The mode, on two rows.
    label(ui, x0, text_y(y), "Mode", true);
    let rows: [&[Mode]; 2] = [&Mode::ALL[..5], &Mode::ALL[5..]];
    let mut i = 0u8;
    for modes in rows {
        let labels: Vec<&str> = modes.iter().map(|m| m.label()).collect();
        let chosen = modes.iter().position(|m| *m == f.mode).map(|p| p as u8 + i);
        segs(ui, Rect::new(cx, y, right - cx, 22.0), ai::SEG_MODE, i, &labels, chosen, f.busy, "Ce que l'IA doit écrire");
        i += modes.len() as u8;
        y += ROW;
    }

    // The length.
    label(ui, x0, text_y(y), "Mesures", true);
    let labels: Vec<String> = ai::BARS.iter().map(|b| b.to_string()).collect();
    let labels: Vec<&str> = labels.iter().map(String::as_str).collect();
    let chosen = ai::BARS.iter().position(|b| *b == f.bars).map(|p| p as u8);
    segs(ui, Rect::new(cx, y, 250.0, 22.0), ai::SEG_BARS, 0, &labels, chosen, f.busy, "La longueur du pattern, en mesures");
    y + ROW
}

/// The model row (Claude's three presets beside its field), then the key (Claude) or the server (Ollama), from `y`.
fn model_and_key(ui: &mut Ui, f: &AiForm, x0: f32, cx: f32, right: f32, mut y: f32) {
    let t = ui.t;
    let font = Font::new(13);
    let lh = ui.c.line_height(font);
    let text_y = |y: f32| (y + 11.0 - lh / 2.0).round();

    // The model: Claude's three presets beside its field.
    label(ui, x0, text_y(y), "Modèle", true);
    let presets_w = if f.provider == Provider::Claude { 252.0 } else { 0.0 };
    let b = Rect::new(cx, y - 1.0, right - cx - presets_w - if presets_w > 0.0 { 8.0 } else { 0.0 }, 24.0);
    field(ui, b, &f.model, f.focus == ai::F_MODEL, DHit::Form(FHit::Field(ai::F_MODEL)), "Le nom du modèle");
    if f.provider == Provider::Claude {
        let chosen = os_ai::claude::MODELS.iter().position(|m| *m == f.model.text.trim()).map(|p| p as u8);
        segs(ui, Rect::new(right - presets_w, y, presets_w, 22.0), ai::SEG_PRESET, 0, &["Opus", "Sonnet", "Haiku"], chosen, f.busy, "Opus 5.5 (le meilleur), Sonnet 5.5 ou Haiku 5.5 (le plus rapide)");
    }
    y += ROW;

    // The key (Claude) or the server (Ollama).
    match f.provider {
        Provider::Claude => {
            label(ui, x0, text_y(y), "Clé API", true);
            let forget_w = if f.stored { 120.0 } else { 0.0 };
            let b = Rect::new(cx, y - 1.0, right - cx - if f.stored { forget_w + 8.0 } else { 0.0 }, 24.0);
            let masked = ai::masked_field(&f.key);
            field(ui, b, &masked, f.focus == ai::F_THIRD, DHit::Form(FHit::Field(ai::F_THIRD)), "Votre clé Anthropic : gardée dans le Trousseau macOS, jamais dans le projet");
            if f.key.text.is_empty() && f.focus != ai::F_THIRD {
                let hint = if f.stored { "Clé enregistrée dans le Trousseau" } else { "sk-ant-…  (gardée dans le Trousseau macOS)" };
                ui.c.text_clip(font, b.x + 8.0, (b.cy() - lh / 2.0).round(), b.w - 16.0, t.text_faint, hint);
            }
            if f.stored {
                let fb = Rect::new(right - forget_w, y - 3.0, forget_w, 28.0);
                small_button(ui, fb, "Oublier la clé", FHit::Skip, !f.busy, "Retirer la clé du Trousseau macOS");
            }
        }
        Provider::Ollama => {
            label(ui, x0, text_y(y), "Serveur", true);
            let b = Rect::new(cx, y - 1.0, right - cx, 24.0);
            field(ui, b, &f.url, f.focus == ai::F_THIRD, DHit::Form(FHit::Field(ai::F_THIRD)), "L'adresse d'Ollama (http://localhost:11434 par défaut)");
        }
        Provider::Apple => {}
    }
}

/// The last error, the preview and the buttons, from `y`.
fn after_settings(ui: &mut Ui, r: Rect, f: &AiForm, x0: f32, right: f32, mut y: f32) {
    let t = ui.t;
    let font = Font::new(13);
    let lh = ui.c.line_height(font);
    let text_y = |y: f32| (y + 11.0 - lh / 2.0).round();

    // The last error, what the words were understood as (read again as they are typed), or what the task or mode does.
    let understood = if f.task == Task::Create { os_ai::intent::read(&f.prompt.text).summary() } else { String::new() };
    let line = match &f.error {
        Some(e) => e.clone(),
        None if f.task == Task::Analyze => "L'IA commente ce que contient le projet (tempo, canaux, patterns, mixage) ; rien n'est modifié.".into(),
        None if f.task == Task::Ask => "L'IA répond d'après le guide de l'application (menus, raccourcis) ; rien n'est modifié.".into(),
        None if !understood.is_empty() => format!("Compris : {understood}"),
        None if f.mode.needs_context() => "Ce mode part des notes du pattern courant.".into(),
        None => "Le résultat s'insère dans un nouveau pattern ; Cmd+Z l'annule.".into(),
    };
    let ink = if f.error.is_some() { t.record } else if understood.is_empty() { t.text_dim } else { t.accent };
    ui.c.text_clip(font, x0, text_y(y), right - x0, ink, &line);
    y += 24.0;

    // The preview, or the answer (taller: the mode and length rows are not there).
    if f.task == Task::Create {
        preview(ui, Rect::new(x0, y, right - x0, PREVIEW_H), f);
    } else {
        answer(ui, Rect::new(x0, y, right - x0, PREVIEW_H + CREATE_ROWS), f);
    }

    // Effacer, then the main button.
    let bw = (ui.c.text_width(font, "Génération…") + 28.0).max(BTN_W).round();
    let b = Rect::new(r.right() - 14.0 - bw, r.bottom() - 12.0 - BTN_H, bw, BTN_H);
    let act = Action::Dlg(DHit::Form(FHit::Main));
    let down = ui.down(b, &act);
    let hint = match f.task {
        Task::Create if f.preview.is_some() => "Insérer dans un nouveau pattern (Entrée)",
        Task::Create => "Demander à l'IA (Entrée)",
        Task::Analyze => "Faire analyser le projet par l'IA (Entrée)",
        Task::Ask => "Poser la question à l'IA (Entrée)",
    };
    let hov = !f.busy && ui.hit(b, act, hint);
    button(ui, b, f.main_label(), true, hov, down && !f.busy, false);
    if f.busy {
        ui.veil(b, t.sunken);
    }
    if (f.preview.is_some() || f.answer.is_some()) && !f.busy {
        let ew = (ui.c.text_width(font, "Effacer") + 28.0).max(BTN_W).round();
        let e = Rect::new(b.x - 8.0 - ew, b.y, ew, BTN_H);
        let act = Action::Dlg(DHit::Form(FHit::Auto));
        let down = ui.down(e, &act);
        let hov = ui.hit(e, act, "Oublier ce résultat pour en générer un autre");
        button(ui, e, "Effacer", false, hov, down, false);
    }
}

/// A strip of segments, `labels[i]` hitting `FHit::Seg(row, first + i)`.
#[allow(clippy::too_many_arguments)]
fn segs(ui: &mut Ui, strip: Rect, row: u8, first: u8, labels: &[&str], chosen: Option<u8>, busy: bool, hint: &'static str) {
    let t = ui.t;
    let font = Font::new(13);
    ui.c.fill_rrect(strip, 11.0, t.sunken);
    let sw = strip.w / labels.len() as f32;
    for (i, text) in labels.iter().enumerate() {
        let k = first + i as u8;
        let b = Rect::new((strip.x + i as f32 * sw).round(), strip.y, sw.round(), strip.h);
        let hov = !busy && hit(ui, b, DHit::Form(FHit::Seg(row, k)), hint);
        kit::pill(ui.c, t, b, text, font, kit::State::new(hov, false, chosen == Some(k)));
    }
    if busy {
        ui.veil(strip, t.sunken);
    }
}

/// A plain button hitting `h`.
fn small_button(ui: &mut Ui, b: Rect, text: &str, h: FHit, enabled: bool, hint: &'static str) {
    let t = ui.t;
    let act = Action::Dlg(DHit::Form(h));
    let down = enabled && ui.down(b, &act);
    let hov = enabled && ui.hit(b, act, hint);
    button(ui, b, text, false, hov, down, false);
    if !enabled {
        ui.veil(b, t.sunken);
    }
}

/// The answer in words, wrapped to `p`'s width; what does not fit ends in an ellipsis.
fn answer(ui: &mut Ui, p: Rect, f: &AiForm) {
    let t = ui.t;
    let font = Font::new(13);
    let lh = ui.c.line_height(font);
    ui.c.fill_rrect(p, 8.0, t.sunken);
    let Some(text) = &f.answer else {
        let text = if f.busy { "Réflexion en cours… (Échap ferme et abandonne)" } else { "La réponse apparaîtra ici." };
        let w = ui.c.text_width(font, text);
        ui.c.text(font, (p.cx() - w / 2.0).round(), (p.cy() - lh / 2.0).round(), t.text_faint, text);
        return;
    };
    let inner = p.w - 24.0;
    let step = (lh + 3.0).round();
    let fits = ((p.h - 20.0) / step).floor().max(1.0) as usize;
    let mut lines = wrap(text, inner, |s| ui.c.text_width(font, s));
    if lines.len() > fits {
        lines.truncate(fits);
        if let Some(last) = lines.last_mut() {
            while !last.is_empty() && ui.c.text_width(font, &format!("{last} …")) > inner {
                last.pop();
            }
            last.push_str(" …");
        }
    }
    ui.c.push_clip(p);
    let mut y = p.y + 10.0;
    for l in &lines {
        ui.c.text(font, p.x + 12.0, y.round(), t.text, l);
        y += step;
    }
    ui.c.pop_clip();
}

/// `text` cut into lines no wider than `width` (as `measure` says), at spaces, keeping its own line breaks; a word
/// too long for a line gets one of its own.
pub fn wrap(text: &str, width: f32, mut measure: impl FnMut(&str) -> f32) -> Vec<String> {
    let mut out = Vec::new();
    for para in text.lines() {
        let mut line = String::new();
        for word in para.split_whitespace() {
            let candidate = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if line.is_empty() || measure(&candidate) <= width {
                line = candidate;
            } else {
                out.push(std::mem::take(&mut line));
                line = word.to_string();
            }
        }
        out.push(line);
    }
    while out.last().is_some_and(String::is_empty) {
        out.pop();
    }
    out
}

/// The mini piano roll: each track's notes in its role's colour over bar lines, a legend at the top.
fn preview(ui: &mut Ui, p: Rect, f: &AiForm) {
    let t = ui.t;
    let font = Font::new(12);
    let lh = ui.c.line_height(font);
    ui.c.fill_rrect(p, 8.0, t.sunken);
    let Some(g) = &f.preview else {
        let text = if f.busy { "Génération en cours… (Échap ferme et abandonne)" } else { "L'aperçu apparaîtra ici." };
        let w = ui.c.text_width(font, text);
        ui.c.text(font, (p.cx() - w / 2.0).round(), (p.cy() - lh / 2.0).round(), t.text_faint, text);
        return;
    };
    // The legend: the pattern's name, then each role.
    let mut x = p.x + 10.0;
    let ly = p.y + 6.0;
    x += ui.c.text(font, x, ly, t.text, &format!("{}  ·  {} notes", g.name, g.note_count())) + 14.0;
    for tr in g.tracks.iter().filter(|tr| !tr.notes.is_empty()) {
        if x > p.right() - 60.0 {
            break;
        }
        ui.c.fill_rrect(Rect::new(x, ly + (lh - 8.0) / 2.0, 8.0, 8.0), 2.0, role_color(tr.role));
        x += 12.0;
        x += ui.c.text(font, x, ly, t.text_dim, tr.role.channel_name()) + 12.0;
    }
    let area = Rect::new(p.x + 8.0, p.y + lh + 12.0, p.w - 16.0, p.h - lh - 20.0);
    roll(ui, area, g, f.bars);
}

/// `g`'s notes in `area`: time across (`bars` of 16 steps), pitch up.
fn roll(ui: &mut Ui, area: Rect, g: &Generated, bars: u8) {
    let t = ui.t;
    let steps = g
        .tracks
        .iter()
        .flat_map(|tr| tr.notes.iter())
        .map(|n| n.start + n.length)
        .fold(f32::from(bars.max(1)) * 16.0, f32::max);
    let (lo, hi) = g
        .tracks
        .iter()
        .flat_map(|tr| tr.notes.iter())
        .fold((127u8, 0u8), |(lo, hi), n| (lo.min(n.key), hi.max(n.key)));
    if lo > hi {
        return;
    }
    let (lo, hi) = (lo.saturating_sub(1), hi.saturating_add(1).min(127));
    let rows = f32::from(hi - lo + 1);
    let kh = area.h / rows;
    ui.c.push_clip(area);
    // Bar and beat lines.
    let mut s = 0.0;
    while s <= steps {
        let x = (area.x + s / steps * area.w).round();
        let bar = (s as u32).is_multiple_of(16);
        ui.c.fill_rect(Rect::new(x, area.y, 1.0, area.h), if bar { t.glyph_dim.with_alpha(110) } else { t.glyph_dim.with_alpha(40) });
        s += 4.0;
    }
    for tr in &g.tracks {
        let c = role_color(tr.role);
        for n in &tr.notes {
            let x = area.x + n.start.max(0.0) / steps * area.w;
            let w = (n.length / steps * area.w).max(2.0);
            let y = area.y + f32::from(hi - n.key.min(hi).max(lo)) * kh;
            let alpha = 120 + (u16::from(n.velocity.min(127)) * 135 / 127) as u8;
            ui.c.fill_rrect(Rect::new(x, y + 0.5, w - 1.0, (kh - 1.0).max(1.5)), 1.5, c.with_alpha(alpha));
        }
    }
    ui.c.pop_clip();
}

#[cfg(test)]
mod tests {
    use super::wrap;

    #[test]
    fn wrap_cuts_at_spaces_and_keeps_line_breaks() {
        let w = |s: &str| s.chars().count() as f32;
        assert_eq!(wrap("un deux trois quatre", 9.0, w), ["un deux", "trois", "quatre"]);
        assert_eq!(wrap("a\n\nb c", 3.0, w), ["a", "", "b c"]);
        assert_eq!(wrap("anticonstitutionnellement x", 5.0, w), ["anticonstitutionnellement", "x"]);
        assert!(wrap("", 5.0, w).is_empty());
    }
}
