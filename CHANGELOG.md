# Changelog

All notable changes to GreenLemonStudio. Versions follow [Semantic Versioning](https://semver.org/).
Toutes les modifications notables de GreenLemonStudio (le français suit l'anglais).

## [1.0.2] - 2026-12-11

### Added
- **Apple Intelligence** in the AI assistant: Apple's on-device model (FoundationModels) is now the default provider
  on the Mac. Free, offline, no API key. Needs macOS 26 or later on Apple silicon with Apple Intelligence turned on.
  A small Swift helper (`glstudio-apple-ai`, built by `os-ai`'s build script and shipped inside the app) runs the
  model; the app talks to it on a separate thread. Claude and Ollama are still available.

## [1.0.1] - 2026-12-11

### Added
- **TOOLS ▸ AI assistant...** (Ctrl/Cmd+I): the AI assistant now has a menu entry, not only a shortcut.

## [1.0.0] - 2026-12-11

First release of GreenLemonStudio, a fork of [Lemon Studio](https://github.com/ItsAlphaNeon/Lemon-Studio) by
ItsAlphaNeon and contributors (GPL-3.0-or-later). Built for macOS on Apple silicon.

### Added
- **Music AI assistant** (Cmd+I, new `os-ai` crate). Claude (default) or local Ollama. Generates drums, melody,
  chords, bass/808 or a full beat; Variation, Continue, Harmonize and Humanize act on the current pattern. Preview
  before insert, one undo step. API key in the macOS Keychain or `ANTHROPIC_API_KEY`, never in a file. Network calls
  run on their own thread. The old Cmd+I shortcut ("Wait for input") moves to Cmd+Shift+I.
- **Liquid Glass**: translucent floating windows with a subtle sheen. It can be turned off and follows macOS
  "Reduce transparency".
- **Imported animated wallpapers**: a video (MP4, MOV, M4V, WebM, MKV, AVI) or GIF loops behind the windows, with
  blur (Off/Light/Strong) and veil, kept between sessions. Decoded by `ffmpeg` (optional) on a separate thread.
- **GLStudio themes**: Rose pâle, Rose nuit, Clair, Sombre, Green Lemon, with the `#F4C2D7` accent. Original themes
  kept.
- **Crash recovery**: after an abnormal exit, a dialog offers to open the latest autosave. Autosave every 5 minutes
  by default (was 10).
- Lemon Studio settings are copied (never moved) to the GreenLemonStudio folder on first launch.

### Changed
- Renamed to GreenLemonStudio: the program is `glstudio`, the app is `GreenLemonStudio.app`
  (`com.overclocker972.glstudio`), with a new green lemon icon. The About page credits Lemon Studio.
- Plugin IDs, the `.lemon` project format and the `lemonstudio` Cargo package are unchanged, so projects and plugin
  presets stay compatible with Lemon Studio.

### Fixed
- Stuck notes and growing audio load from instrument rack steps that never got a note off (#507).
- Stop and quit hung when the engine was overloaded (#507, from upstream 6d0bbeb8).
- A held plugin note never ended when the note pool was full (#507, from upstream 7008c2e3).
- VST3 note offs now carry their note on's note id (#494, from upstream 729e3bd0).
- Deleting a mixer track now removes it (#488).
- Citrus is at full level in both channels when centred (#305).
- FL Studio 11 projects keep their channel names (#305).
- The Playback tool no longer cuts a note on a vertical move (#305).
- FL native plugin entries play on a CLAP plugin of the same name (#402).
- Docked plugin windows pass over the browser like other windows (#479).
- A toolbar flexible space can be resized by its right edge (#489).
- Mixer names keep their row at any height in the "Wide alt" layout (#513).
- A reversed channel sample is drawn reversed in the playlist (#502).
- Other fixes from the #305 fork: Citrus Mod X/Y automation, Ctrl+H "Stop sound", renaming audio and automation
  clips, and Ctrl/Alt + right-click erasing piano roll notes.
- Vulnerable dependencies updated (serde_json, url, rustix, tokio).
- Zero compiler and clippy warnings.

---

## [1.0.2] - 11/12/2026 (français)

### Ajouté
- **Apple Intelligence** dans l'assistant IA : le modèle intégré au Mac (FoundationModels) devient le fournisseur
  par défaut. Gratuit, hors ligne, sans clé API. Demande macOS 26 ou plus récent, Apple silicon et Apple
  Intelligence activée. Un petit programme Swift (`glstudio-apple-ai`, compilé par le script de build d'`os-ai` et
  livré dans l'app) fait tourner le modèle, sur un thread à part. Claude et Ollama restent disponibles.

## [1.0.1] - 11/12/2026 (français)

### Ajouté
- **TOOLS ▸ AI assistant...** (Ctrl/Cmd+I) : l'assistant IA a désormais une entrée de menu, en plus du raccourci.

## [1.0.0] - 11/12/2026 (français)

Première version de GreenLemonStudio, fork de [Lemon Studio](https://github.com/ItsAlphaNeon/Lemon-Studio)
(ItsAlphaNeon et contributeurs, GPL-3.0-or-later), pour macOS sur puce Apple.

### Ajouts
- **Assistant IA musical** (Cmd+I) : Claude (par défaut) ou Ollama en local. Batterie, mélodie, accords, basse/808,
  beat complet ; Variation, Continuer, Harmoniser, Humaniser. Aperçu avant insertion, une seule étape d'annulation.
  Clé API dans le trousseau macOS, jamais dans un fichier. L'ancien Cmd+I (« Attente ») passe à Cmd+Shift+I.
- **Liquid Glass** : fenêtres flottantes translucides, désactivable, respecte « Réduire la transparence ».
- **Fonds d'écran animés importés** : vidéo ou GIF en boucle derrière les fenêtres, avec flou et voile (`ffmpeg`
  optionnel).
- **Thèmes GLStudio** : Rose pâle, Rose nuit, Clair, Sombre, Green Lemon.
- **Récupération après plantage** et sauvegarde automatique toutes les 5 minutes.
- Copie (jamais déplacement) des réglages Lemon Studio au premier lancement.

### Modifications
- Nouveau nom GreenLemonStudio (`glstudio`, `GreenLemonStudio.app`), nouvelle icône, crédits dans « À propos ».
- Format `.lemon`, identifiants de plugins et paquet Cargo `lemonstudio` inchangés : compatibilité conservée.

### Corrections
- Voir la liste anglaise ci-dessus (issues #305, #402, #479, #488, #489, #494, #502, #507, #513) et `BUGS.md`.
