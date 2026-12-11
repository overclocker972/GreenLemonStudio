// Copyright (C) 2026 ItsAlphaNeon
// Copyright (C) 2026 overclocker972
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Animated workspace wallpaper (GreenLemonStudio): a video or GIF the user imports plays in a loop behind the windows.
//!
//! Decoding is left to `ffmpeg` (an optional tool: `brew install ffmpeg`), started as a child process that writes raw
//! frames, already cut to the workspace's proportions, scaled to its size in device pixels and blurred when asked. A
//! reader thread takes them in, lays the veil over them and keeps the latest; the UI thread only copies that frame to
//! the canvas when it repaints. Nothing here touches the audio thread, and nothing here blocks the UI: a missing tool or
//! a file that does not decode leaves the plain workspace.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// A frame: width, height and `0x00RRGGBB` pixels.
pub type Frame = (usize, usize, Vec<u32>);

/// File extensions played as video (the rest are read as still pictures).
pub const EXTENSIONS: [&str; 7] = ["mp4", "mov", "m4v", "webm", "gif", "mkv", "avi"];

/// Frames per second the wallpaper plays at: smooth enough behind the windows, light on the CPU.
const FPS: u32 = 24;

/// A new size waits this long before the decoder restarts at it (a window being resized).
const RESIZE_WAIT: Duration = Duration::from_millis(400);

/// Whether `name` is played as an animated wallpaper (by its extension).
pub fn is_video(name: &str) -> bool {
    Path::new(name.trim())
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| EXTENSIONS.iter().any(|x| x.eq_ignore_ascii_case(e)))
}

/// The `ffmpeg` program: on the `PATH`, or where Homebrew and MacPorts put it (an app started from the Finder does not
/// see the shell's `PATH`).
pub fn ffmpeg() -> Option<PathBuf> {
    let name = if cfg!(windows) { "ffmpeg.exe" } else { "ffmpeg" };
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path)
        .chain(["/opt/homebrew/bin", "/usr/local/bin", "/opt/local/bin"].map(PathBuf::from))
        .map(|d| d.join(name))
        .find(|p| p.is_file())
}

/// How strongly the wallpaper is blurred, from `prefs::WALLPAPER_BLUR` (0 off, 1 light, 2 strong).
pub fn blur_radius(level: usize, scale: f32) -> usize {
    match level {
        1 => (6.0 * scale).round() as usize,
        2 => (18.0 * scale).round() as usize,
        _ => 0,
    }
}

/// How much of the workspace colour covers the wallpaper, from `prefs::WALLPAPER_VEIL` (0 off ... 3 strong), out of 256.
pub fn veil_amount(level: usize) -> u32 {
    [0, 64, 115, 166][level.min(3)]
}

/// `px` faded toward `color` (`0x00RRGGBB`) by `amount` / 256.
pub fn veil(px: &mut [u32], color: u32, amount: u32) {
    if amount == 0 {
        return;
    }
    let keep = 256 - amount.min(256);
    let (cr, cg, cb) = ((color >> 16 & 0xff) * amount, (color >> 8 & 0xff) * amount, (color & 0xff) * amount);
    for p in px {
        let r = ((*p >> 16 & 0xff) * keep + cr) >> 8;
        let g = ((*p >> 8 & 0xff) * keep + cg) >> 8;
        let b = ((*p & 0xff) * keep + cb) >> 8;
        *p = r << 16 | g << 8 | b;
    }
}

/// `px` (`w` x `h`) blurred: three box passes of `radius` each way, close to a Gaussian blur.
pub fn blur(w: usize, h: usize, px: &mut [u32], radius: usize) {
    if radius == 0 || w == 0 || h == 0 || px.len() < w * h {
        return;
    }
    let mut line = Vec::new();
    for _ in 0..3 {
        for y in 0..h {
            box_line(&mut px[y * w..(y + 1) * w], 1, radius, &mut line);
        }
        for x in 0..w {
            box_line(&mut px[x..], w, radius, &mut line);
        }
    }
}

/// One box pass over `n` pixels of `px` `step` apart (a row or a column), the edges held.
fn box_line(px: &mut [u32], step: usize, radius: usize, line: &mut Vec<u32>) {
    let n = (px.len() - 1) / step + 1;
    line.clear();
    line.extend((0..n).map(|i| px[i * step]));
    let at = |i: isize| line[i.clamp(0, n as isize - 1) as usize];
    let r = radius as isize;
    let span = (2 * radius + 1) as u32;
    let (mut sr, mut sg, mut sb) = (0u32, 0u32, 0u32);
    for i in -r..=r {
        let p = at(i);
        sr += p >> 16 & 0xff;
        sg += p >> 8 & 0xff;
        sb += p & 0xff;
    }
    for i in 0..n as isize {
        px[i as usize * step] = (sr / span) << 16 | (sg / span) << 8 | sb / span;
        let (add, sub) = (at(i + r + 1), at(i - r));
        sr = sr + (add >> 16 & 0xff) - (sub >> 16 & 0xff);
        sg = sg + (add >> 8 & 0xff) - (sub >> 8 & 0xff);
        sb = sb + (add & 0xff) - (sub & 0xff);
    }
}

/// What a player was started for: the file, the size in device pixels, the blur radius and the veil.
#[derive(Clone, PartialEq, Debug)]
pub struct Want {
    pub path: PathBuf,
    pub w: usize,
    pub h: usize,
    pub blur: usize,
    pub veil: (u32, u32),
}

/// The `ffmpeg` filter for `want`: a loop at `FPS`, cut to the proportions and scaled to the size, blurred at a quarter
/// of the size (much cheaper, and the blur hides the scaling).
fn filter(want: &Want) -> String {
    let (w, h) = (want.w, want.h);
    let mut f = format!("fps={FPS},scale={w}:{h}:force_original_aspect_ratio=increase:flags=bilinear,crop={w}:{h}");
    if want.blur > 0 {
        let sigma = (want.blur as f32 / 4.0).max(1.0);
        f += &format!(",scale={}:{}:flags=bilinear,gblur=sigma={sigma:.1},scale={w}:{h}:flags=bilinear", (w / 4).max(2), (h / 4).max(2));
    }
    f + ",format=bgr0"
}

/// A video playing as the wallpaper: the `ffmpeg` process and the latest frame its reader thread took in.
pub struct Player {
    pub want: Want,
    child: Child,
    latest: Arc<Mutex<Option<Frame>>>,
    fresh: Arc<AtomicBool>,
    /// The frame drawn last (kept to draw again until a new one comes).
    shown: Option<Frame>,
    started: Instant,
}

impl Player {
    /// Starts `ffmpeg` on `want`; `None` without the tool or when it does not start.
    pub fn start(want: Want) -> Option<Player> {
        let mut child = Command::new(ffmpeg()?)
            .args(["-nostdin", "-hide_banner", "-loglevel", "error", "-stream_loop", "-1", "-re", "-i"])
            .arg(&want.path)
            .args(["-an", "-vf", &filter(&want), "-f", "rawvideo", "-pix_fmt", "bgr0", "-"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let mut out = child.stdout.take()?;
        let latest = Arc::new(Mutex::new(None));
        let fresh = Arc::new(AtomicBool::new(false));
        let (w, h, (color, amount)) = (want.w, want.h, want.veil);
        let (to, flag) = (latest.clone(), fresh.clone());
        std::thread::Builder::new()
            .name("wallpaper-video".into())
            .spawn(move || {
                let mut bytes = vec![0u8; w * h * 4];
                // Ends when the process does (killed, or the file could not be read).
                while out.read_exact(&mut bytes).is_ok() {
                    let mut px: Vec<u32> = bytes.as_chunks::<4>().0.iter().map(|p| u32::from_le_bytes(*p) & 0xff_ffff).collect();
                    veil(&mut px, color, amount);
                    if let Ok(mut l) = to.lock() {
                        *l = Some((w, h, px));
                    }
                    flag.store(true, Ordering::Release);
                    crate::wake_ui();
                }
            })
            .ok()?;
        Some(Player { want, child, latest, fresh, shown: None, started: Instant::now() })
    }

    /// Whether a frame came since the last call (the workspace is to be repainted).
    pub fn take_fresh(&self) -> bool {
        self.fresh.swap(false, Ordering::AcqRel)
    }

    /// The frame to draw: the newest one, else the one drawn last; `None` before the first.
    pub fn frame(&mut self) -> Option<&Frame> {
        if let Some(f) = self.latest.lock().ok().and_then(|mut l| l.take()) {
            self.shown = Some(f);
        }
        self.shown.as_ref()
    }

    /// Whether the `ffmpeg` process has ended (it loops, so only when it could not read the file).
    pub fn ended(&mut self) -> bool {
        self.child.try_wait().is_ok_and(|s| s.is_some())
    }

    /// Whether the player was started long enough ago to be restarted for a new size.
    pub fn may_restart(&self) -> bool {
        self.started.elapsed() >= RESIZE_WAIT
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn videos_are_known_by_their_extension() {
        assert!(is_video("/a/b/loop.MP4"));
        assert!(is_video("clouds.gif"));
        assert!(is_video(" rain.webm "));
        assert!(!is_video("/a/wall.png"));
        assert!(!is_video("noext"));
    }

    #[test]
    fn the_veil_fades_toward_the_colour() {
        let mut px = vec![0x00ff_0000, 0x0000_00ff];
        veil(&mut px, 0x0000_0000, 128);
        assert_eq!(px, vec![0x007f_0000, 0x0000_007f]);
        let mut px = vec![0x0012_3456];
        veil(&mut px, 0x00ff_ffff, 0);
        assert_eq!(px, vec![0x0012_3456], "no veil keeps the picture");
    }

    #[test]
    fn blur_keeps_a_flat_picture_and_spreads_an_edge() {
        let mut flat = vec![0x0040_8020; 12 * 7];
        blur(12, 7, &mut flat, 3);
        assert!(flat.iter().all(|&p| p == 0x0040_8020));
        // A white column on black spreads to its neighbours.
        let (w, h) = (9, 5);
        let mut px = vec![0u32; w * h];
        for y in 0..h {
            px[y * w + 4] = 0x00ff_ffff;
        }
        blur(w, h, &mut px, 1);
        assert!(px[4] < 0x00ff_ffff && px[3] > 0 && px[5] > 0);
        assert_eq!(px[4], px[w * 2 + 4], "the same down the column");
    }

    #[test]
    fn the_filter_cuts_scales_and_blurs() {
        let want = Want { path: "x.mp4".into(), w: 800, h: 600, blur: 0, veil: (0, 0) };
        assert_eq!(filter(&want), "fps=24,scale=800:600:force_original_aspect_ratio=increase:flags=bilinear,crop=800:600,format=bgr0");
        let want = Want { blur: 12, ..want };
        assert!(filter(&want).contains(",scale=200:150:flags=bilinear,gblur=sigma=3.0,scale=800:600:flags=bilinear,"));
    }

    /// With `ffmpeg` installed, a generated clip plays: frames of the asked size come in a loop.
    #[test]
    fn a_clip_plays_when_ffmpeg_is_there() {
        let Some(tool) = ffmpeg() else { return };
        let dir = std::env::temp_dir().join(format!("glstudio-video-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let clip = dir.join("clip.gif");
        let made = Command::new(tool)
            .args(["-nostdin", "-loglevel", "error", "-y", "-f", "lavfi", "-i", "color=c=red:s=32x16:d=0.5:r=10"])
            .arg(&clip)
            .status();
        if !made.is_ok_and(|s| s.success()) {
            return;
        }
        let mut p = Player::start(Want { path: clip.clone(), w: 20, h: 10, blur: 0, veil: (0, 0) }).expect("starts");
        let until = Instant::now() + Duration::from_secs(10);
        while p.frame().is_none() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(20));
        }
        let (w, h, px) = p.frame().expect("a frame").clone();
        assert_eq!((w, h, px.len()), (20, 10, 200));
        let red = |q: u32| (q >> 16 & 0xff) > 0xc0 && (q >> 8 & 0xff) < 0x40;
        assert!(px.iter().all(|&q| red(q)), "{:06x}", px[0]);
        drop(p);
        let _ = std::fs::remove_file(&clip);
        let _ = std::fs::remove_dir(&dir);
    }
}
