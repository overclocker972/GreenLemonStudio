// Copyright (C) 2026 overclocker972
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! On a Mac, compiles the Apple Intelligence helper (`swift/glstudio-apple-ai.swift`) next to the app's executable
//! (target/<profile>/glstudio-apple-ai), where `os_ai::apple` looks for it and bundle-app copies it from. Elsewhere,
//! or without a Swift able to build against FoundationModels (macOS 26 SDK), it only warns: the app builds anyway and
//! the Apple provider says it is unavailable.

use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=swift/glstudio-apple-ai.swift");
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    // OUT_DIR is target/<profile>/build/os-ai-<hash>/out, or target/<profile>/build/os-ai/<hash>/out in newer Cargo:
    // the folder of the executables holds that `build` folder.
    let Some(dir) = out.ancestors().find(|p| p.file_name().is_some_and(|n| n == "build")).and_then(|p| p.parent()) else {
        println!("cargo:warning=unexpected OUT_DIR; the Apple Intelligence helper was not built");
        return;
    };
    let dest = dir.join("glstudio-apple-ai");
    let target = match std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("aarch64") => "arm64-apple-macos26.0",
        _ => "x86_64-apple-macos26.0",
    };
    let status = Command::new("xcrun")
        .args(["swiftc", "-O", "-target", target, "swift/glstudio-apple-ai.swift", "-o"])
        .arg(&dest)
        .status();
    match status {
        Ok(s) if s.success() => {}
        Ok(_) | Err(_) => println!(
            "cargo:warning=the Apple Intelligence helper was not built (it needs Swift with the macOS 26 SDK); the \
             app builds without it"
        ),
    }
}
