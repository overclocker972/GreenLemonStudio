# Architecture de GreenLemonStudio (GLStudio)

Document de travail rédigé pendant l'analyse du code (étapes 2 et 3). Il décrit le code de Lemon Studio tel qu'il a
été récupéré, et les endroits où GLStudio le modifie.

## Version d'origine

| Élément | Valeur |
|---|---|
| Dépôt | https://github.com/ItsAlphaNeon/Lemon-Studio (remote `upstream`) |
| Commit d'origine | `af041242b62fcddeb265e34d2a9dae5e9b3f5c18` (2026-12-07, merge de la PR #495) |
| Tag le plus proche | `nightly-2026.12.8.1` |
| Version du workspace | `0.0.1` (pré-alpha) |
| Langage | Rust, édition 2024 (compilé avec rustc 1.100.1) |
| Licence | GPL-3.0-or-later |
| Interface | **Aucun framework d'UI** (ni egui, ni iced, ni slint, ni Tauri) : un **canevas CPU maison** (`os-ui`, sur `tiny-skia` pour les formes et `fontdue`/`swash` pour le texte), affiché dans des fenêtres **winit 0.30**. Mode immédiat : chaque image est entièrement redessinée depuis l'état. |
| Audio | **cpal** (Core Audio sur macOS) |

## Les crates (workspace Cargo, environ 367 000 lignes de Rust)

| Crate | Rôle |
|---|---|
| `os-model` | Modèle de données du projet, sans aucune E/S (patterns, canaux, notes, mixer, playlist, automations) |
| `os-flp` | Lecture et écriture **sans perte** des `.flp` (flux d'événements) et des `.lemon`, et conversion vers le modèle |
| `os-smf` | Fichiers MIDI standard |
| `os-engine` | Moteur audio : séquenceur, sampler, mixer, routage, effets, enveloppes, automations, règles de notes |
| `os-dsp` | Briques DSP : courbes de niveau, panoramique, glissements de gain, matrice de mixage, égaliseur |
| `os-theme` | Couleurs : jetons nommés, skins (Lemon, Citrus), thèmes `.flstheme`, réglage TSL global |
| `os-ui` | Canevas CPU, rendu du texte, kit de widgets commun |
| `os-session` | La session sans fenêtre : projet, transport (lecture), périphériques, MIDI, plugins, enregistrement, ouverture et sauvegarde, historique d'annulation, réglages, **control plane** |
| `os-app` | Toute l'interface : éditeurs (rack, piano roll, playlist, mixer), menus, dialogues. `app.rs` fait à lui seul 25 800 lignes |
| `lemonstudio` | Le programme : fenêtres winit, cadres des éditeurs de plugins, fenêtres détachées, splash, barre de menus macOS |
| `os-host`, `os-clap`, `os-vst3`, `os-vst2`, `os-vst2-bridge` | Hébergement des plugins CLAP, VST3 et VST2 (le VST2 est isolé dans un processus séparé) |
| `os-hostlink`, `os-plugkit` | Protocole et pièces d'éditeur communs aux plugins maison |
| `os-ai` | Assistant IA (GreenLemonStudio) : trait `MusicAiProvider`, fournisseurs Claude et Ollama, clé API dans le trousseau macOS |
| `os-paths` | Dossiers utilisateur (réglages, thèmes, presets) |
| `os-native` | Accès natifs (macOS : Cocoa) |
| `plugins/*` | 30 plugins intégrés : Lemon Sampler, Lemon Trio (`lemon-3x-osc`), Citrus, Smith, Drum Sampler, Slicer, SoundFont, effets… Chacun est aussi compilé en VST3/CLAP |
| `tools/*` | Outils en ligne de commande : `flp-dump`, `os-render`, `os-play`, `bundle-app` (crée le `.app` macOS), `bundle-plugins`, `updater`, `watermark` (vérifie les en-têtes de copyright) |

## Moteur audio : threads, buffers, communication UI ↔ audio

```
 Thread UI (winit, boucle d'événements)
   │  état `app::State` → `Session` (projet + historique)
   │  commandes (Play/Stop/édition) ──► file de commandes
   ▼
 Thread "feeder" (os-session/transport.rs)
   │  possède les `Engine` (lecture, moteur live, queue de reverb)
   │  calcule des ticks entiers ──► file sans verrou (1 bloc périphérique + 3 à 6 ms de marge)
   ▼
 Callback cpal (os-session/device.rs `build`)
      copie seulement depuis la file (`Mix::block`) ; aucun calcul, aucun verrou bloquant
```

- **Le callback cpal ne fait que recopier** des blocs déjà calculés. Un bloc que le feeder n'a pas fini compte comme
  un « underrun » (silence), mais le callback ne bloque jamais.
- Le feeder calcule le moteur **tick par tick**. Une édition pendant la lecture construit un nouvel `Engine` sur le
  thread UI, puis l'échange (`Stream::swap`, `Engine::continue_from`).
- Les instruments et effets hébergés sont derrière des `Mutex`, mais le thread audio n'utilise que **`try_lock`** :
  une instance occupée saute son bloc au lieu de bloquer (`os-engine/src/chain.rs`, `instrument.rs`).
- Sous Linux, priorité temps réel via rtkit (`rt.rs`). Sous macOS, le thread est élevé dans `transport`.
- Un limiteur de sécurité (« guard ») dans `device.rs` atténue le son en cas de saturation, puis revient
  progressivement à la normale.

## Modèle de données (`os-model`)

- `Project` : `ppq` (ticks par noire), tempo, signature, `channels`, `patterns`, `mixer` (pistes), `arrangements`
  (playlist), automations, marqueurs, infos du morceau.
- `Channel` : `kind` (`Sampler`, `Plugin`, `AudioClip`, `Automation`, `Layer`), nom, couleur, volume, pan, piste du
  mixer, `sound` (sample), `misc` (règles de notes : polyphonie, mono, portamento, groupes de coupure).
- `Pattern` : nom, couleur, longueur, `notes` et points de contrôle.
- `Note` : `channel`, `position` et `length` en ticks (**longueur 0 = un pas du step sequencer**), `key` (MIDI,
  60 = C5), `velocity` (0..128), `pan`, `fine_pitch`, `slide`, `porta`, `color`…
- `MixerTrack` : volume, pan, routages, 10 slots d'effets (`SlotPlugin`), égaliseur 3 bandes.
- `Arrangement`, `Clip` (`ClipSource` : pattern, audio, automation) et `PlaylistTrack`.
- Chaque objet porte un `Id` stable pendant la session (non sauvegardé dans le fichier).

## Ouverture et sauvegarde

- Format natif : `.lemon`. Les `.flp` (FL Studio 10 et plus) sont lus et convertis, et le fichier d'origine n'est
  jamais écrasé.
- `os-flp` garantit qu'une lecture suivie d'une écriture reproduit le fichier **octet pour octet**, et conserve tels
  quels les événements inconnus.
- `os-session/project_io.rs` (partie session) et `App::open` / `App::write_project` (partie interface).
- Sauvegardes : `os-session/backup.rs` (sauvegarde auto dans `<dossier utilisateur>/Projects/Backup`, copie de
  l'ancien fichier avant chaque écrasement).

## Annulation (`os-session/history.rs`)

Une seule liste d'étapes nommées pour tout le projet. Toutes les commandes du control plane sont annulables (une
étape contient les commandes qui l'annulent).

## Le control plane (point de branchement de l'IA)

`os-session/src/control/` : un jeu de commandes JSON (`add_channel`, `add_pattern`, `add_notes`, `set_notes`,
`set_step`, `set_tempo`…) documenté dans `docs/control-plane.md`.
- `os_app::control_ui::apply(state, by, name, commands)` applique une liste de commandes en **une seule étape
  d'annulation**, nommée `name`, entièrement ou pas du tout.
- `control_ui::propose(...)` prépare une proposition que l'utilisateur accepte ou rejette.
- Le même jeu de commandes est exposé en JSON-RPC sur un socket local (`--control`).

## Assistant IA (étape 4)

- `os-ai` (sans dépendance à l'interface) : types `Request`, `Generated` (pistes par rôle, notes symboliques
  `start`/`length` en temps, `key`, `velocity`), trait `MusicAiProvider`. Le modèle répond en **JSON strict**
  (schéma JSON imposé), validé avant usage.
  - `claude.rs` : API Claude en HTTP direct (pas de SDK Rust officiel), `POST /v1/messages`, modèle
    `claude-opus-5-5`, réflexion adaptative, sortie au format `json_schema`.
  - `ollama.rs` : `POST {url}/api/chat`, `stream: false`, `format` = le même schéma.
  - `keychain.rs` : la clé est lue dans le trousseau macOS (service `com.overclocker972.glstudio`, compte
    `anthropic-api-key`), sinon dans la variable `ANTHROPIC_API_KEY`. **Jamais dans le code ni les réglages.**
- `os-app/src/ai_ui.rs` et `views/ai_form.rs` : formulaire (Cmd+I ; Attente passe à Cmd+Shift+I), modes
  (batterie, mélodie, accords, basse/808, beat complet, Variation, Continuer, Harmoniser, Humaniser), aperçu.
  - L'appel réseau tourne sur un thread `glstudio-ai` ; le résultat revient par un canal `mpsc` et
    `wake_ui()`, lu par `ai_tick` sur le thread UI. **Le thread audio n'est jamais concerné.**
  - Insertion : nouveau pattern (plus petit numéro libre), canaux nommés d'après les rôles (Lemon Trio pour les
    parties tonales, Lemon Sampler vide pour la batterie ; un canal existant du même nom est réutilisé), le tout
    en **une seule étape d'annulation** (Cmd+Z).

## Interface et couleurs

- `os-ui` : canevas CPU (`tiny-skia`), coordonnées logiques multipliées par le facteur d'échelle.
- `os-theme` :
  - `Color` (sRGB et alpha, `mix`, `shade`, conversion TSL) ;
  - `Palette` : jetons nommés, plus des couleurs « role-mapped » (`Palette::s/a/h/tx/led`) ;
  - `design.rs` : skins `Lemon` (gris neutres et jaune citron) et `Citrus` ;
  - `fl.rs` : fichiers `.flstheme` ;
  - `presets.rs` : 25 thèmes intégrés (`themes/*.flstheme`).
- `os-app/theme_library.rs`, `theme_adjust.rs` : Réglages > Thème.
- `os-theme/glstudio.rs` : accent rose pâle `#F4C2D7` et noms des thèmes GLStudio (listés en premier dans
  `presets.rs`).
- États survol, enfoncé et désactivé : `os-ui/kit.rs` (`Metrics`, `kit::face`), commun à tous les thèmes.
- `os-app/glass.rs` : Liquid Glass. Opacité `SEE` des fenêtres flottantes et reflet (`sheen`), appliqués dans
  `views/mod.rs` après `end_layer`. Coupé si « Réduire la transparence » (lu une fois par session) ou si la
  fenêtre est agrandie ou détachée. Le défilement par copie (`blit`) du playlist est coupé quand il est
  translucide.
- `os-app/wallpaper.rs` : image de fond (PNG/JPEG) d'un thème ou importée, flou et voile (`prefs.rs` :
  `WALLPAPER_BLUR`, `WALLPAPER_VEIL`, `LIQUID_GLASS`).
- `os-app/video_wall.rs` : fond animé (vidéo ou GIF). Un thread lit les images décodées par `ffmpeg` et les
  passe à l'interface (`wallpaper_tick`). Rien sur le thread audio.

## Points de branchement prévus

| Fonction | Où |
|---|---|
| IA (étape 4) | Fait : voir « Assistant IA » ci-dessus (`os-ai`, `os-app/src/ai_ui.rs`). |
| Thème (étape 5) | Fait : voir « Interface et couleurs » (`glstudio.rs`, `glass.rs`, `video_wall.rs`, `wallpaper.rs`). |
| Sauvegarde auto et récupération (étape 3) | `os-session/backup.rs`, `prefs.rs` (`AUTOSAVE`), démarrage dans `lemonstudio/main.rs` |
| Renommage (étape 6) | `os-paths` (`APP`, `LEGACY`), `tools/bundle-app`, titres de fenêtres, `splash.rs`, `menu_bar.rs` |
