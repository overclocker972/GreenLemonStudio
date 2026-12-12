// Copyright (C) 2026 ItsAlphaNeon
// Copyright (C) 2026 overclocker972
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! `cargo run -p bundle-app [-- --install]` (macOS): builds GreenLemonStudio in release mode and writes
//! `<target>/bundled/GreenLemonStudio.app`: the program, its icon and an `Info.plist` that lets the Finder open `.flp`
//! projects with it and says why it uses the microphone (without that, macOS does not let an app hear its audio
//! inputs: the mixer tracks' inputs and audio recording). The icon is drawn by `tools/logo/glstudio_icon.py`:
//! `assets/glstudio.icns`. An `assets/glstudio.car` (an Icon Composer catalog, compiled by Xcode's `actool`), when there
//! is one, becomes the bundle's `Assets.car`, the icon macOS 26 and later draw in every appearance. The
//! bundle is signed ad hoc, as Apple silicon requires of any program it runs. `--install` copies it to
//! `~/Applications`.
//!
//! The release workflow builds with `LEMON_VERSION` set (a nightly's `YEAR.MONTH.DAY.N`, or a release's semantic
//! version), which the bundle's version follows; otherwise it is the workspace's. With `LEMON_CHANNEL` set to `nightly`
//! it is `GreenLemonStudio Nightly.app`, an app of its own beside GreenLemonStudio, with the night icon
//! `assets/glstudio-nightly.icns`.
//!
//! Paths under the builder's home folder (Cargo's registry and git checkouts, which Rust writes into the program for
//! panic messages) are written as `~`, so the bundle does not carry the builder's user name.
//!
//! The macOS counterpart of Linux's desktop entry (`crates/os-app/assets/lemonstudio.desktop`).

use std::path::PathBuf;
use std::process::Command;

const EXE: &str = "glstudio";
/// The helper that runs Apple's on-device model (crates/os-ai/swift).
const APPLE_AI: &str = "glstudio-apple-ai";

/// What the bundle is called, and which icon it has.
struct Identity {
    name: &'static str,
    identifier: &'static str,
    /// The stem of the icon files in `assets`.
    icon: &'static str,
}

fn identity(channel: Option<&str>) -> Identity {
    if channel == Some("nightly") {
        Identity { name: "GreenLemonStudio Nightly", identifier: "com.overclocker972.glstudio.nightly", icon: "glstudio-nightly" }
    } else {
        Identity { name: "GreenLemonStudio", identifier: "com.overclocker972.glstudio", icon: "glstudio" }
    }
}

fn main() {
    if !cfg!(target_os = "macos") {
        eprintln!("bundle-app: app bundles are a macOS thing; on Linux install the desktop entry (see the README)");
        std::process::exit(1);
    }
    let install = std::env::args().any(|a| a == "--install");
    let id = identity(std::env::var("LEMON_CHANNEL").ok().as_deref());
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().expect("repository root");
    let target = std::env::var_os("CARGO_TARGET_DIR").map(PathBuf::from).unwrap_or_else(|| root.join("target"));
    let target = if target.is_relative() { root.join(target) } else { target };
    let ok = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .args(["build", "--release", "--bin", EXE, "-p", "lemonstudio"])
        .current_dir(&root)
        .env("CARGO_TARGET_DIR", &target)
        .env("CARGO_ENCODED_RUSTFLAGS", rustflags())
        .status()
        .expect("cargo")
        .success();
    assert!(ok, "build of os-app failed");

    let app = target.join("bundled").join(format!("{}.app", id.name));
    if app.exists() {
        std::fs::remove_dir_all(&app).expect("remove the old bundle");
    }
    let contents = app.join("Contents");
    let (macos, resources) = (contents.join("MacOS"), contents.join("Resources"));
    std::fs::create_dir_all(&macos).expect("bundle folders");
    std::fs::create_dir_all(&resources).expect("bundle folders");
    std::fs::copy(target.join("release").join(EXE), macos.join(EXE)).expect("copy the program");
    // The Apple Intelligence helper (os-ai's build script makes it when the Mac's SDK has FoundationModels); the
    // program looks for it next to itself.
    let helper = target.join("release").join(APPLE_AI);
    if helper.is_file() {
        std::fs::copy(&helper, macos.join(APPLE_AI)).expect("copy the Apple AI helper");
        run(Command::new("codesign").args(["--force", "--sign", "-"]).arg(macos.join(APPLE_AI)), "codesign");
    } else {
        eprintln!("bundle-app: no {APPLE_AI} (needs macOS 26's SDK); the app will offer Claude and Ollama only");
    }
    let assets = root.join("crates/os-app/assets");
    let car = assets.join(format!("{}.car", id.icon));
    std::fs::write(contents.join("Info.plist"), info_plist(&id, car.exists())).expect("Info.plist");
    std::fs::write(contents.join("PkgInfo"), "APPL????").expect("PkgInfo");
    if car.exists() {
        std::fs::copy(&car, resources.join("Assets.car")).expect("copy the icon");
    }
    std::fs::copy(assets.join(format!("{}.icns", id.icon)), resources.join(format!("{EXE}.icns"))).expect("copy the icon");
    run(Command::new("codesign").args(["--force", "--sign", "-"]).arg(&app), "codesign");
    println!("{}", app.display());

    if install {
        let dir = PathBuf::from(std::env::var_os("HOME").expect("HOME")).join("Applications");
        let to = dir.join(format!("{}.app", id.name));
        if to.exists() {
            std::fs::remove_dir_all(&to).expect("remove the installed bundle");
        }
        std::fs::create_dir_all(&dir).expect("~/Applications");
        // `ditto` keeps the signature's extended attributes.
        run(Command::new("ditto").arg(&app).arg(&to), "ditto");
        println!("installed to {}", to.display());
    }
}

/// The caller's Rust flags (`CARGO_ENCODED_RUSTFLAGS`, else `RUSTFLAGS`), plus one that writes the home folder as `~`.
fn rustflags() -> String {
    let mut flags: Vec<String> = match std::env::var("CARGO_ENCODED_RUSTFLAGS") {
        Ok(f) if !f.is_empty() => f.split('\x1f').map(String::from).collect(),
        _ => std::env::var("RUSTFLAGS").unwrap_or_default().split_whitespace().map(String::from).collect(),
    };
    if let Some(home) = std::env::var_os("HOME").filter(|h| !h.is_empty()) {
        let remap = format!("--remap-path-prefix={}=~", home.to_string_lossy());
        if !flags.contains(&remap) {
            flags.push(remap);
        }
    }
    flags.join("\x1f")
}

fn run(cmd: &mut Command, what: &str) {
    assert!(cmd.status().unwrap_or_else(|e| panic!("{what}: {e}")).success(), "{what} failed");
}

/// The bundle's (short version, build version): `CFBundleShortVersionString` takes three numbers at most, so a
/// nightly's `2026.11.7.1` is `2026.11.7` there and whole as `CFBundleVersion`.
fn versions() -> (String, String) {
    let full = std::env::var("LEMON_VERSION").ok().filter(|v| !v.is_empty()).unwrap_or_else(|| env!("CARGO_PKG_VERSION").into());
    let short = full.split(['-', '+']).next().unwrap_or("").split('.').take(3).collect::<Vec<_>>().join(".");
    (short, full)
}

/// `catalog`: the bundle has an `Assets.car`, whose icon `CFBundleIconName` names.
fn info_plist(id: &Identity, catalog: bool) -> String {
    let (short, version) = versions();
    let icon_name = if catalog { format!("\n\t<key>CFBundleIconName</key>\n\t<string>{EXE}</string>") } else { String::new() };
    let Identity { name, identifier, .. } = id;
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>CFBundleName</key>
	<string>{name}</string>
	<key>CFBundleDisplayName</key>
	<string>{name}</string>
	<key>CFBundleExecutable</key>
	<string>{EXE}</string>
	<key>CFBundleIdentifier</key>
	<string>{identifier}</string>
	<key>CFBundleIconFile</key>
	<string>{EXE}</string>{icon_name}
	<key>CFBundlePackageType</key>
	<string>APPL</string>
	<key>CFBundleShortVersionString</key>
	<string>{short}</string>
	<key>CFBundleVersion</key>
	<string>{version}</string>
	<key>CFBundleInfoDictionaryVersion</key>
	<string>6.0</string>
	<key>LSApplicationCategoryType</key>
	<string>public.app-category.music</string>
	<key>LSMinimumSystemVersion</key>
	<string>11.0</string>
	<key>NSHighResolutionCapable</key>
	<true/>
	<key>NSMicrophoneUsageDescription</key>
	<string>GreenLemonStudio records and monitors your audio inputs on its mixer tracks.</string>
	<key>CFBundleDocumentTypes</key>
	<array>
		<dict>
			<key>CFBundleTypeName</key>
			<string>FL Studio project</string>
			<key>CFBundleTypeRole</key>
			<string>Editor</string>
			<key>LSHandlerRank</key>
			<string>Alternate</string>
			<key>CFBundleTypeExtensions</key>
			<array>
				<string>flp</string>
			</array>
		</dict>
	</array>
</dict>
</plist>
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A nightly is an app of its own: its name, its identifier (so macOS keeps its permissions apart) and its icon.
    #[test]
    fn a_nightly_is_an_app_of_its_own() {
        let id = identity(Some("nightly"));
        let plist = info_plist(&id, false);
        assert_eq!(id.icon, "glstudio-nightly");
        assert!(plist.contains("<string>GreenLemonStudio Nightly</string>") && plist.contains("<string>com.overclocker972.glstudio.nightly</string>"), "{plist}");
        for channel in [None, Some("stable")] {
            let id = identity(channel);
            let plist = info_plist(&id, false);
            assert_eq!(id.icon, "glstudio");
            assert!(plist.contains("<string>GreenLemonStudio</string>") && plist.contains("<string>com.overclocker972.glstudio</string>"), "{plist}");
            assert!(plist.contains("<key>CFBundleExecutable</key>\n\t<string>glstudio</string>"), "{plist}");
        }
    }

    /// The catalog's icon is named only when the bundle has an `Assets.car`; the `.icns` is always there.
    #[test]
    fn the_icon_catalog_is_optional() {
        let without = info_plist(&identity(None), false);
        assert!(!without.contains("CFBundleIconName") && without.contains("<key>CFBundleIconFile</key>\n\t<string>glstudio</string>"), "{without}");
        let with = info_plist(&identity(None), true);
        assert!(with.contains("<key>CFBundleIconName</key>\n\t<string>glstudio</string>"), "{with}");
    }
}
