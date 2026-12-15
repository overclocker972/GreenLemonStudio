<p align="right"><b>English</b> · <a href="README.fr.md">Français</a></p>

<p align="center">
  <img src="crates/os-app/assets/glstudio.png" width="128" alt="GreenLemonStudio icon">
</p>

<h1 align="center">GreenLemonStudio</h1>

<p align="center">
  <b>A free music studio for the Mac, with an AI that writes beats with you.</b><br>
  Drums, melodies, chords and 808s in a few seconds, right on your Mac, offline and with no account.
</p>

<p align="center">
  <a href="https://github.com/overclocker972/GreenLemonStudio/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/overclocker972/GreenLemonStudio?style=flat-square&color=F4C2D7&label=version"></a>
  <a href="https://github.com/overclocker972/GreenLemonStudio/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/overclocker972/GreenLemonStudio/total?style=flat-square&color=8BC34A"></a>
  <a href="LICENSE"><img alt="License: GPL-3.0-or-later" src="https://img.shields.io/badge/license-GPL--3.0--or--later-blue?style=flat-square"></a>
  <img alt="macOS Apple silicon" src="https://img.shields.io/badge/macOS-Apple%20silicon-black?style=flat-square&logo=apple">
  <img alt="Written in Rust" src="https://img.shields.io/badge/made%20with-Rust-B7410E?style=flat-square&logo=rust">
</p>

<p align="center">
  <a href="https://github.com/overclocker972/GreenLemonStudio/releases/latest"><img alt="Download for Mac" src="https://img.shields.io/badge/Download_for_Mac-.dmg-F4C2D7?style=for-the-badge&logo=apple&logoColor=white" height="44"></a>
</p>

<p align="center">
  <img src="docs/assets/screenshot.webp" width="860" alt="GreenLemonStudio">
</p>

<p align="center">
  <a href="#-highlights">Highlights</a> ·
  <a href="#-screenshots">Screenshots</a> ·
  <a href="#-installation">Installation</a> ·
  <a href="#-getting-started">Getting started</a> ·
  <a href="#-the-ai-assistant">AI assistant</a> ·
  <a href="#-keyboard-shortcuts">Shortcuts</a> ·
  <a href="#-faq">FAQ</a> ·
  <a href="#-build-from-source">Build</a>
</p>

---

GreenLemonStudio (GLStudio) is a free and open-source digital audio workstation (DAW) written in Rust. It is a
**fork of [Lemon Studio](https://github.com/ItsAlphaNeon/Lemon-Studio)** by ItsAlphaNeon and the Lemon Studio
contributors: the audio engine, instruments, effects, arranger and mixer all come from there. GLStudio adds an AI
assistant, a new look and a safety net for your projects.

> [!WARNING]
> GLStudio is built on Lemon Studio, which is still **pre-alpha**. Keep backups of your projects.

## ✨ Highlights

<table>
<tr>
<td width="50%" valign="top">

🤖 **Music AI assistant**<br>
Drums, melody, chords, bass/808 or a full beat from one sentence. Preview first, insert in one key, undo in one
step.

</td>
<td width="50%" valign="top">

🍎 **Apple Intelligence built in**<br>
The default AI runs on your Mac: free, offline, no API key, nothing to install. Claude and Ollama are optional.

</td>
</tr>
<tr>
<td valign="top">

🫧 **Liquid Glass**<br>
Floating windows are slightly translucent, with a subtle sheen. Follows macOS "Reduce transparency".

</td>
<td valign="top">

🎞️ **Animated wallpapers**<br>
Loop a video (MP4, MOV, WebM, MKV…) or a GIF behind your windows, with adjustable blur and veil.

</td>
</tr>
<tr>
<td valign="top">

🎨 **Five new themes**<br>
Rose pâle, Rose nuit, Clair, Sombre and Green Lemon. The original themes are still there.

</td>
<td valign="top">

💾 **Autosave and crash recovery**<br>
Your project is saved every 5 minutes. After a crash, GLStudio offers to reopen your unsaved work.

</td>
</tr>
<tr>
<td valign="top">

🎹 **A complete studio**<br>
Arranger, piano roll, instrument rack, mixer and effects, all from Lemon Studio.

</td>
<td valign="top">

🐞 **Bug fixes**<br>
Stuck notes, a mixer track that could not be deleted and more. See the [CHANGELOG](CHANGELOG.md).

</td>
</tr>
</table>

## 📸 Screenshots

<table>
<tr>
<td align="center" width="50%"><img src="docs/assets/screenshot-arranger.webp" alt="Arranger"><br><sub><b>Arranger</b>: lay out your patterns and audio</sub></td>
<td align="center" width="50%"><img src="docs/assets/screenshot-piano-roll.webp" alt="Piano roll"><br><sub><b>Piano roll</b>: write and edit notes</sub></td>
</tr>
<tr>
<td align="center"><img src="docs/assets/screenshot-mixer.webp" alt="Mixer"><br><sub><b>Mixer</b>: tracks, effects and routing</sub></td>
<td align="center"><img src="docs/assets/screenshot-instrument-rack.webp" alt="Instrument rack"><br><sub><b>Instrument rack</b>: your sounds and the step sequencer</sub></td>
</tr>
</table>

<sub>Screenshots of the Lemon Studio interface that GLStudio is built on.</sub>

## 📦 Installation

**Requirements:** a Mac with Apple silicon (M1 or later). For the Apple Intelligence assistant: macOS 26 or later
with Apple Intelligence turned on.

1. Download the **`.dmg`** file from the [latest release](https://github.com/overclocker972/GreenLemonStudio/releases/latest).
2. Open it and drag **GreenLemonStudio** to **Applications**.
3. Launch it from Applications or Launchpad.

<details>
<summary><b>macOS says it "can't verify" the app?</b></summary>

<br>

GreenLemonStudio is free and not signed with a paid Apple developer certificate, so macOS asks for confirmation the
first time:

1. Try to open the app once, then click **Done**.
2. Open **System Settings ▸ Privacy & Security**, scroll down and click **Open Anyway** next to GreenLemonStudio.
3. Confirm. You only need to do this once.

You can also right-click the app in Applications and choose **Open**.

</details>

<details>
<summary><b>Want animated video wallpapers?</b></summary>

<br>

Videos are decoded by [`ffmpeg`](https://ffmpeg.org/), which is optional. Install it with
[Homebrew](https://brew.sh/):

```bash
brew install ffmpeg
```

Without it, still pictures (PNG, JPEG) work as wallpapers.

</details>

On first launch, GLStudio copies your Lemon Studio settings if it finds them. The originals are never moved or
changed.

## 🚀 Getting started

1. **Open GreenLemonStudio.** An empty project is ready.
2. **Press <kbd>⌘</kbd> <kbd>I</kbd>** to open the AI assistant.
3. **Type an idea**, for example *"dark trap in A minor, 140 BPM"*, pick **Beat complet** and press
   <kbd>Enter</kbd>.
4. **Listen to the preview**, then press <kbd>Enter</kbd> again to insert it into a new pattern.
5. **Press <kbd>Space</kbd>** to play. Open the piano roll (<kbd>F7</kbd>) to edit the notes and the mixer
   (<kbd>F9</kbd>) to add effects.
6. **Save** with <kbd>⌘</kbd> <kbd>S</kbd> and **export** to audio with <kbd>⌘</kbd> <kbd>R</kbd>.

## 🤖 The AI assistant

Open it with <kbd>⌘</kbd> <kbd>I</kbd> or **TOOLS ▸ AI assistant...**

### Pick a provider (once)

| Provider | Price | Where it runs | What you need |
|---|---|---|---|
| 🍎 **Apple (local)**, the default | Free | On your Mac, offline | macOS 26+, Apple silicon, Apple Intelligence turned on in **System Settings ▸ Apple Intelligence & Siri** |
| ✳️ **Claude** | Pay per use | Online | An API key from [console.anthropic.com](https://console.anthropic.com/), pasted into the **Clé API** field |
| 🦙 **Ollama** | Free | On your Mac | [Ollama](https://ollama.com/) installed, then `ollama pull llama3.1` |

- The first use of the Apple model may wait until the Mac has finished downloading it.
- The Claude key is stored in the **macOS Keychain** (or read from `ANTHROPIC_API_KEY`), never in a file.
  **Oublier la clé** removes it.
- Ollama's default address (`http://localhost:11434`) is usually right.

### Modes

| Create from scratch | Work on the open pattern |
|---|---|
| 🥁 **Batterie**: drums | 🔀 **Variation**: a new take on it |
| 🎶 **Mélodie**: a melody | ➡️ **Continuer**: what comes next |
| 🎹 **Accords**: chords | 🎼 **Harmoniser**: add a harmony |
| 🔊 **Basse / 808**: a bass line | 🤏 **Humaniser**: small timing and velocity changes, like a real player |
| 🔥 **Beat complet**: everything at once | |

Choose the length with **Mesures**: 1, 2, 4 or 8 bars.

### How it works

1. Describe what you want in **Demande**.
2. <kbd>Enter</kbd> generates. The preview shows in the window.
3. <kbd>Enter</kbd> again inserts it into a **new pattern**. **Effacer** drops it so you can try again.
   <kbd>Esc</kbd> closes.
4. Changed your mind? <kbd>⌘</kbd> <kbd>Z</kbd> undoes the insert in one step.

> [!TIP]
> Apple's model is small: it has its best ideas on 1 to 4 bars, and Variation, Continuer and Harmoniser work best on a
> short pattern. Humaniser uses no model at all. With Claude, **Opus** gives the best results and **Haiku** is the
> fastest. With Ollama, a bigger model (such as `llama3.1:70b`) writes better ideas but needs a lot of memory.

AI requests run on their own thread: **the audio never stops** while the assistant thinks.

## ⌨️ Keyboard shortcuts

| Action | Shortcut |
|---|---|
| Play / stop | <kbd>Space</kbd> |
| AI assistant | <kbd>⌘</kbd> <kbd>I</kbd> |
| Wait for input (was <kbd>⌘</kbd> <kbd>I</kbd> in Lemon Studio) | <kbd>⇧</kbd> <kbd>⌘</kbd> <kbd>I</kbd> |
| Undo / redo | <kbd>⌘</kbd> <kbd>Z</kbd> / <kbd>⌥</kbd> <kbd>⌘</kbd> <kbd>Z</kbd> |
| Open / save / save as | <kbd>⌘</kbd> <kbd>O</kbd> / <kbd>⌘</kbd> <kbd>S</kbd> / <kbd>⇧</kbd> <kbd>⌘</kbd> <kbd>S</kbd> |
| Export audio | <kbd>⌘</kbd> <kbd>R</kbd> |
| Arranger / instrument rack / piano roll | <kbd>F5</kbd> / <kbd>F6</kbd> / <kbd>F7</kbd> |
| Mixer / browser | <kbd>F9</kbd> / <kbd>⌥</kbd> <kbd>F8</kbd> |
| Tap tempo | <kbd>⌘</kbd> <kbd>F5</kbd> |

## ❓ FAQ

<details>
<summary><b>Is it really free?</b></summary>

<br>

Yes. GreenLemonStudio is free software under the GPL. The default AI (Apple Intelligence) and Ollama are free too.
Only Claude is paid, by Anthropic, per use, and only if you choose it.

</details>

<details>
<summary><b>Does my music leave my Mac?</b></summary>

<br>

Not with Apple (local) or Ollama: everything stays on your Mac. With Claude, your request and the notes of the
current pattern are sent to Anthropic to generate the result.

</details>

<details>
<summary><b>The Apple provider says it is not available.</b></summary>

<br>

Check that you have macOS 26 or later, an Apple silicon Mac, and Apple Intelligence turned on in **System Settings ▸
Apple Intelligence & Siri**. Right after turning it on, the Mac may still be downloading the model: wait a few
minutes and try again. You can switch to Claude or Ollama meanwhile.

</details>

<details>
<summary><b>Can I open my Lemon Studio projects?</b></summary>

<br>

Yes. GLStudio is a fork of Lemon Studio and opens the same projects. Your Lemon Studio settings are copied on first
launch, never moved.

</details>

<details>
<summary><b>GLStudio crashed. Did I lose my work?</b></summary>

<br>

Probably not. GLStudio autosaves every 5 minutes, and on the next launch it offers to open the latest autosave.

</details>

<details>
<summary><b>Is there a Windows or Intel Mac version?</b></summary>

<br>

Not yet. The releases are built for Macs with Apple silicon. You can try [building from source](#-build-from-source)
on other systems, but they are not tested.

</details>

## 🆕 What's new

| Version | Highlights |
|---|---|
| **1.0.2** | **Apple Intelligence** is the default AI: free, offline, no API key. |
| **1.0.1** | **TOOLS ▸ AI assistant...** menu entry. |
| **1.0.0** | First release: AI assistant, Liquid Glass, animated wallpapers, GLStudio themes, crash recovery, bug fixes. |

The full list is in the [CHANGELOG](CHANGELOG.md).

## 🔨 Build from source

You need stable [Rust](https://rustup.rs/) (1.89 or newer) and the Xcode Command Line Tools.

```bash
git clone https://github.com/overclocker972/GreenLemonStudio.git
cd GreenLemonStudio
cargo run -p lemonstudio --release      # builds and runs the glstudio program
```

The program is built as `target/release/glstudio`. The Cargo package is still called `lemonstudio`, so the fork stays
close to the original. Tests, the code layout and the tools are covered in [docs/development.md](docs/development.md).

## 🤝 Contributing

Contributions are welcome!

- 🐞 Found a bug? [Open an issue](https://github.com/overclocker972/GreenLemonStudio/issues/new).
- 🔧 Want to code? Fork the repo, create a branch, run the tests, then open a Pull Request.

If you like GreenLemonStudio, a ⭐ on the repo helps other people find it.

## 📄 License and credits

- GreenLemonStudio is free software under the [GNU General Public License](LICENSE), version 3 or (at your option) any
  later version. It comes **without any warranty**.
- Copyright (C) 2026 ItsAlphaNeon and the Lemon Studio contributors. Changes are Copyright (C) 2026 overclocker972.
  Each source file names its copyright holders in its header.
- Third-party components keep their authors' copyright and licences. Their notices are in
  [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt).
- The author of Lemon Studio asks that its code not be used in ArtCraft. This is a request, not a licence term.

### Trademarks

FL Studio is a trademark of Image-Line Software. GreenLemonStudio is an independent project and is **not affiliated
with, sponsored by or endorsed by Image-Line or FL Studio**. FL Studio and its `.flp` format are referred to only to
describe interoperability. VST and ASIO are registered trademarks of Steinberg Media Technologies GmbH. Apple, Mac,
macOS and Apple Intelligence are trademarks of Apple Inc. Lemon Studio belongs to its authors, and GreenLemonStudio is
not an official Lemon Studio project.
