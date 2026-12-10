// Copyright (C) 2026 ItsAlphaNeon
// Copyright (C) 2026 overclocker972
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Crash recovery (GreenLemonStudio). A window session leaves a marker file in the user folder while it runs and takes
//! it away when it closes normally. A marker found at the next start means the last session did not close normally
//! (a crash, a forced quit, a power cut): the app then offers to open the newest autosave from the backup folder
//! (`crate::backup::folder`), which the Autosave timer keeps up to date.
//!
//! Everything here runs on the interface thread, once at start and once at exit, never on the audio thread.

use std::path::{Path, PathBuf};

/// The marker's file name in the user folder.
pub const MARKER: &str = "session.running";

/// The marker's path (`None`: no user folder).
pub fn marker() -> Option<PathBuf> {
    os_paths::user_dir().map(|d| d.join(MARKER))
}

/// Starts a session: returns true when the marker was already there (the last session did not close normally), then
/// writes it.
pub fn begin_in(marker: &Path) -> bool {
    let crashed = marker.exists();
    if let Some(dir) = marker.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(marker, std::process::id().to_string());
    crashed
}

/// Ends a session normally: the marker goes.
pub fn end_in(marker: &Path) {
    let _ = std::fs::remove_file(marker);
}

/// The newest autosave in `dir` (a `.lemon` or `.flp` whose name says "autosaved"), by modification time.
pub fn newest_autosave_in(dir: &Path) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or_default();
            let ext = p.extension().and_then(|e| e.to_str()).unwrap_or_default().to_ascii_lowercase();
            name.contains("(autosaved on ") && (ext == "lemon" || ext == "flp")
        })
        .filter_map(|p| Some((std::fs::metadata(&p).ok()?.modified().ok()?, p)))
        .max_by_key(|(t, _)| *t)
        .map(|(_, p)| p)
}

/// Starts a window session: the autosave to offer when the last session did not close normally.
pub fn begin() -> Option<PathBuf> {
    let crashed = begin_in(&marker()?);
    if !crashed {
        return None;
    }
    newest_autosave_in(&crate::backup::folder()?)
}

/// Ends a window session normally.
pub fn end() {
    if let Some(m) = marker() {
        end_in(&m);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("glstudio-recovery-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// A first start finds no marker; a start after a session that never ended finds it; a normal end takes it away.
    #[test]
    fn the_marker_tells_a_crash_from_a_normal_exit() {
        let d = dir("marker");
        let m = d.join(MARKER);
        assert!(!begin_in(&m), "first start: nothing to recover");
        assert!(begin_in(&m), "the session never ended: a crash");
        end_in(&m);
        assert!(!m.exists());
        assert!(!begin_in(&m), "after a normal exit: nothing to recover");
        let _ = std::fs::remove_dir_all(d);
    }

    /// Only autosaves count, the newest wins; overwritten copies and other files are left out.
    #[test]
    fn the_newest_autosave_is_offered() {
        let d = dir("newest");
        assert_eq!(newest_autosave_in(&d), None);
        std::fs::write(d.join("song (overwritten on 12-1-2026 at 10h00).lemon"), b"x").unwrap();
        std::fs::write(d.join("notes.txt"), b"x").unwrap();
        assert_eq!(newest_autosave_in(&d), None);
        let old = d.join("song (autosaved on 12-1-2026 at 10h00).lemon");
        std::fs::write(&old, b"x").unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        let new = d.join("untitled (autosaved on 12-1-2026 at 10h05).lemon");
        std::fs::write(&new, b"x").unwrap();
        assert_eq!(newest_autosave_in(&d), Some(new));
        assert_eq!(newest_autosave_in(&d.join("absent")), None);
        let _ = std::fs::remove_dir_all(d);
    }
}
