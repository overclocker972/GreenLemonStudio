// Copyright (C) 2026 ItsAlphaNeon
// Copyright (C) 2026 overclocker972
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! The Anthropic API key, kept in the macOS Keychain (a generic password, service `com.overclocker972.glstudio`).
//! It is never written to the settings, a project or a log. Without a stored key, the `ANTHROPIC_API_KEY` variable of
//! the environment is used, if set (handy for a build run from a terminal).

pub const SERVICE: &str = "com.overclocker972.glstudio";
pub const ACCOUNT: &str = "anthropic-api-key";
pub const ENV: &str = "ANTHROPIC_API_KEY";

/// Stores `key` (trimmed), replacing any key already there.
pub fn save(key: &str) -> Result<(), String> {
    let key = key.trim();
    if key.is_empty() {
        return Err("clé vide".into());
    }
    store(key)
}

/// The stored key, else the environment's; None when there is neither.
pub fn load() -> Option<String> {
    fetch().or_else(|| std::env::var(ENV).ok()).map(|k| k.trim().to_string()).filter(|k| !k.is_empty())
}

/// Whether a key is stored in the Keychain itself (not counting the environment).
pub fn stored() -> bool {
    fetch().is_some()
}

/// Removes the stored key; nothing stored is not an error.
pub fn forget() -> Result<(), String> {
    remove()
}

/// How a key is shown: its start and end only.
pub fn masked(key: &str) -> String {
    let chars: Vec<char> = key.trim().chars().collect();
    if chars.len() <= 12 {
        return "•".repeat(chars.len().min(8));
    }
    let head: String = chars[..7].iter().collect();
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("{head}…{tail}")
}

#[cfg(target_os = "macos")]
fn store(key: &str) -> Result<(), String> {
    security_framework::passwords::set_generic_password(SERVICE, ACCOUNT, key.as_bytes()).map_err(|e| format!("trousseau : {e}"))
}

#[cfg(target_os = "macos")]
fn fetch() -> Option<String> {
    let bytes = security_framework::passwords::get_generic_password(SERVICE, ACCOUNT).ok()?;
    String::from_utf8(bytes).ok().filter(|k| !k.trim().is_empty())
}

#[cfg(target_os = "macos")]
fn remove() -> Result<(), String> {
    match security_framework::passwords::delete_generic_password(SERVICE, ACCOUNT) {
        Ok(()) => Ok(()),
        // errSecItemNotFound
        Err(e) if e.code() == -25300 => Ok(()),
        Err(e) => Err(format!("trousseau : {e}")),
    }
}

#[cfg(not(target_os = "macos"))]
fn store(_key: &str) -> Result<(), String> {
    Err(format!("pas de trousseau sur ce système : définissez la variable {ENV}"))
}

#[cfg(not(target_os = "macos"))]
fn fetch() -> Option<String> {
    None
}

#[cfg(not(target_os = "macos"))]
fn remove() -> Result<(), String> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_keys() {
        assert_eq!(masked("sk-ant-api03-abcdefghijklmnop-WXYZ"), "sk-ant-…WXYZ");
        assert_eq!(masked("short"), "•••••");
        assert!(save("   ").is_err());
    }
}
