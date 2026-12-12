# Progression de GreenLemonStudio

## Étape 1 — Suppression de l'application installée (10/12/2026)
- Supprimé : `App/Lemon Studio Nightly.app` (43 Mo) sur le disque secondaire et
  `~/Library/Application Support/Lemon Studio` (3 Mo : réglages, cache des plugins, programme de mise à jour).
- Pas d'autre trace (Preferences, Caches, Saved Application State, ~/.config).
- `com.lemon.lvoverseas` (CapCut) a été laissé : il n'a aucun rapport avec Lemon Studio.
- Le dossier `GLStudio-sauvegarde`, à la racine du disque, contient les sauvegardes de projets musicaux : il ne
  faut jamais y toucher (règle du projet). Il est intact (vérifié le 11/12/2026).

## Étape 2 — Code source et vérification de la version d'origine (10/12/2026)
- Clone dans `/Volumes/<disque>/GreenLemonStudio`, remote `upstream` vers le dépôt d'origine, branche `main`.
- Outils installés : rustup (Homebrew), Rust stable 1.100.1, clippy, rustfmt.
- `cargo build --release -p lemonstudio` : OK en 4 min 22 s, binaire de 37 Mo.
- Vérifications sans fenêtre (control plane `--serve` et `--render`) :
  - création d'un canal Lemon Trio, d'un canal Citrus, de patterns, de notes et de pas : OK, chaque action est une
    étape d'annulation ;
  - sauvegarde `.lemon` : OK ;
  - export WAV d'un projet placé dans la playlist : OK, Trio crête 0,21 et Citrus crête 0,39 ;
  - ouverture d'un `.flp` réel (FL Studio, 8 canaux) : OK, 9 plugins chargés en 2 s. Le rendu est silencieux parce
    que les samples FL Studio (« 808 Kick »…) et les clips audio du projet ne sont pas sur ce Mac.
- Interface : l'app se lance avec un projet, reste stable (3,8 % de CPU au repos, 120 Mo) et se ferme proprement.
  Les tests à la souris n'ont pas été faits : les autorisations macOS Accessibilité et Enregistrement de l'écran ne
  sont pas accordées à Claude.
- Détails : `ARCHITECTURE.md`.

## Reprise après coupure (11/12/2026)
- Étapes terminées : 1 (suppression de l'ancienne app) et 2 (clone, compilation, vérification de l'original).
- Étape en cours : 3 (analyse et correction des bugs). Déjà faits et validés par commit : B1 (#507, notes bloquées),
  B2 (dépendances vulnérables), B3 (récupération après plantage + sauvegarde automatique toutes les 5 min).
  Point exact de la coupure : nettoyage des avertissements du compilateur et de clippy (73 fichiers), terminé mais
  pas encore validé par commit.
- Vérifications : modifications non validées cohérentes, gardées (pas de stash) ; aucun fichier vide, tronqué ou
  temporaire ; dépôt git sain (`git fsck`) ; `cargo clippy` propre ; `cargo test` : 2 844 tests OK, 0 échec,
  62 ignorés ; `cargo build --release` OK sans avertissement ; l'interface s'affiche (`--screenshot`).
- Problèmes dus à la coupure : aucun dans les fichiers. Dans le nouveau terminal, `cargo` n'était plus dans le PATH
  (rustup Homebrew : `/opt/homebrew/opt/rustup/bin`). Sans rapport avec la coupure : la licence Xcode n'est plus
  acceptée (mise à jour d'Xcode), ce qui bloque l'édition de liens ; contourné avec
  `DEVELOPER_DIR=/Library/Developer/CommandLineTools` (rien n'est changé sur le système).
- Corrigé : la note de l'étape 1 qui proposait de supprimer `GLStudio-sauvegarde` (contraire aux règles).
- Action prévue à ce moment-là (faite depuis, voir l'étape 3) : commit du nettoyage, puis suite de l'étape 3
  (compléter BUGS.md avec les bugs ouverts du dépôt d'origine, en commençant par #488).

## Étape 3 — Analyse et correction des bugs (10–11/12/2026)
- `ARCHITECTURE.md` : organisation du code (crates, threads, flux audio). `BUGS.md` : 15 bugs classés par gravité,
  tous corrigés et testés, puis le tri de toutes les issues ouvertes du dépôt d'origine.
- Corrections, une par commit, chacune avec un test qui échoue sans le correctif :
  - gravité 1 : B1 notes bloquées (#507, 28e2eec3), B3 récupération après plantage et sauvegarde auto toutes les
    5 min (be497774), B12 moteur surchargé qui bloquait Stop et la fermeture (#507, d288f78a) ;
  - gravité 2 : B2 dépendances vulnérables (28e2eec3), B5 niveau centre de Citrus (#305, 77383c72), B13 note-off
    VST3 sans note id (#494, 202e08b8) ;
  - gravité 3 : B4 suppression de piste du mixer (#488, 71d71a78), B6 noms de canaux FL 11 (#305, 77383c72),
    B8 plugins natifs FL joués par leur CLAP (#402, e59b5476), B11 noms coupés du mixer Wide alt (#513, 11d48873),
    B14 note tenue oubliée par le pool plein (#507, fec82569) ;
  - gravité 4 : B7 scrub vertical (#305, 77383c72), B9 fenêtres de plugin sous le Browser (#479, d2ae9e19),
    B10 espace flexible de la barre d'outils (#489, 3612a194), B15 sample inversé dessiné à l'endroit (#502,
    8bbd0442).
- Correctifs du dépôt d'origine portés : 6d0bbeb8, 729e3bd0, une partie de 7008c2e3 (le reste ferait doublon avec
  B1). Le dépôt d'origine n'a rien de plus récent à porter.
- Qualité : zéro avertissement du compilateur et de clippy (f0a53ad6). Le thread audio ne bloque toujours pas
  (aucun verrou ni allocation ajoutés dans le rendu).
- Vérification finale : `cargo test --workspace` : 2 863 tests OK, 0 échec, 62 ignorés (2 844 au début de
  l'étape) ; `cargo clippy --workspace --all-targets` propre.
- Reporté (fonctionnalités, pas des bugs) : mode compact du mixer (#513), forme d'onde plus précise du sampler
  (#502) et les demandes listées en fin de `BUGS.md`.

## Étape 4 — Assistant IA (11/12/2026)
- Nouvelle crate `os-ai` : trait `MusicAiProvider`, fournisseur Claude (par défaut, HTTP direct, sortie JSON
  imposée par schéma) et Ollama (local, optionnel). Clé API dans le trousseau macOS ou `ANTHROPIC_API_KEY`,
  jamais dans le code.
- Génère du MIDI symbolique : batterie, mélodie, accords, basse/808, beat complet ; actions Variation, Continuer,
  Harmoniser, Humaniser sur le pattern courant. Aperçu avant insertion, insertion dans un nouveau pattern en une
  seule étape d'annulation (Cmd+Z).
- Raccourci Cmd+I (l'ancien Cmd+I « Attente » passe à Cmd+Shift+I, menus et docs mis à jour).
- Appels réseau sur un thread à part (`glstudio-ai`), résultat par canal vers l'interface : le thread audio ne
  bloque jamais.
- Bug trouvé par le test et corrigé avant le commit : l'insertion visait un pattern vide existant, que
  `AddPattern` refusait ; elle prend maintenant le plus petit numéro libre.
- Vérification : `cargo test --workspace` : 2 879 tests OK (2 863 avant), 0 échec, 62 ignorés ;
  `cargo clippy --workspace --all-targets` propre.

## Étape 5 — Design (11/12/2026)
- Accent rose pâle `#F4C2D7` et thèmes propres à GLStudio (`os-theme/src/glstudio.rs`, `themes/*.flstheme`) :
  Rose pâle, Rose nuit, Clair, Sombre, Green Lemon, listés en premier ; « Original » garde le skin Lemon
  d'origine. Les 23 thèmes d'origine restent disponibles.
- Liquid Glass (`os-app/src/glass.rs`) : fenêtres flottantes légèrement translucides avec un reflet discret.
  Option dans les réglages (activée par défaut). Respecte « Réduire la transparence » de macOS ; les fenêtres
  agrandies ou détachées restent opaques.
- Fond d'écran importé : image fixe (PNG/JPEG) ou **animée** (vidéo ou GIF, menu « Set animated wallpaper
  (video / GIF)... »), avec flou (Off/Light/Strong) et voile, conservé d'une session à l'autre
  (`video_wall.rs`, `wallpaper.rs`). Les vidéos sont décodées par `ffmpeg` (optionnel : `brew install ffmpeg`)
  sur un thread à part ; sans ffmpeg, un message l'indique et l'image fixe reste possible.
- Le voile du fond d'écran est **désactivé par défaut** (il teintait les images des thèmes ; un test l'a
  détecté).
- Reprise du travail d'une autre IA pendant la coupure : un seul fichier modifié (`os-theme/src/design.rs` :
  champs et méthode inutilisés, couleurs identiques à l'original, tests aux affirmations fausses). Changement
  annulé, copie du patch conservée hors du dépôt. Rien d'autre touché, sauvegardes intactes. Son dossier
  `.freebuff/` (ignoré par git) est laissé en place en attendant l'accord de l'utilisateur.
- Vérification : `cargo test --workspace` sans échec ; `cargo clippy --workspace --all-targets` propre.

## Étape 6 — Renommage (11/12/2026)
- GreenLemonStudio / `glstudio` / `GreenLemonStudio.app` (`com.overclocker972.glstudio`), icône citron vert,
  crédits Lemon Studio dans « À propos ». Réglages Lemon Studio copiés (jamais déplacés) au premier lancement.
- Gardés pour la compatibilité : paquet Cargo `lemonstudio`, identifiants `org.lemonstudio.*`, format `.lemon`.

## Étape 7 — Publication (11/12/2026)
- Licence GPL-3.0 et THIRD-PARTY-NOTICES conservées ; README bilingue FR/EN ; CHANGELOG 1.0.0.
- Recherche de secrets : aucune clé (seulement une fausse clé de test) ; nom du disque de travail retiré de
  DECISIONS.md (puis de tout l'historique, voir « Nettoyage et passage en public »).
- `GreenLemonStudio-1.0.0.dmg` (15,9 Mo, SHA-256 `0f35133d…0a0177`, reconstruit le 11/12) construit par `bundle-app` + `dmg.sh`
  (avec `DEVELOPER_DIR=/Library/Developer/CommandLineTools`, la licence Xcode n'étant pas acceptée).
- Dépôt `overclocker972/GreenLemonStudio`, tag et Release `v1.0.0` (public depuis le 11/12, voir plus bas).

## v1.0.1 — Vérification des 4 points (11/12/2026)
- **IA** : `os-ai` 13 tests OK, `ai_ui` 4 tests OK. Seul accès jusque-là : Cmd+I ; ajout de l'entrée
  **TOOLS ▸ AI assistant...** (Ctrl/Cmd+I). Pas d'appel réel possible ici : il faut une clé API Claude
  (saisie dans le formulaire, gardée dans le trousseau) ou Ollama installé.
- **Esthétique au choix** : thèmes GLStudio dans Réglages ▸ Theme, case Liquid Glass et flou/voile du fond
  d'écran dans Display, fond d'écran image ou animé dans le menu du fond. OK.
- **Logo vert** : `glstudio.png` et `.icns`, citron vert sur fond vert foncé. OK.
- **Outils façon FL Studio** : F5–F9 (Playlist, Channel rack, Piano roll, Browser, Mixer), step sequencer,
  outils du piano roll (arpège, strum, chop, accords, quantize, randomize, LFO, gamme), tapper, clavier tactile.
  Rien de manquant d'évident.
- `cargo test --workspace` : 2 889 OK, 0 échec ; clippy propre. Tag et Release `v1.0.1`
  (`GreenLemonStudio-1.0.1.dmg`, SHA-256 `a05cc05e…d019d6`, reconstruit le 11/12).
- Réglages Lemon Studio copiés vers `~/Library/Application Support/GreenLemonStudio` (ce que l'app fait au
  premier lancement).

## Nettoyage et passage en public (11/12/2026)
- Historique réécrit (`git filter-branch`, 22 commits de GLStudio) : le nom du disque de travail et le chemin
  du dossier personnel n'apparaissent plus dans aucun fichier ni aucun commit. L'arbre de travail est identique.
  Les SHA de ce fichier sont les nouveaux. Ancien historique gardé hors du dépôt dans
  `GreenLemonStudio-historique-avant-nettoyage.bundle`, à côté du dossier du projet.
- Programme : `bundle-app` compile avec `--remap-path-prefix` (le dossier personnel devient `~`), et le
  recompilage des plugins lit le dossier du projet à l'exécution au lieu de l'inscrire dans le programme
  (2584f18f). Les deux .dmg ont été reconstruits et vérifiés (aucun chemin personnel), puis remplacés dans
  les Releases avec leurs nouveaux SHA-256 :
  - 1.0.0 (depuis le tag, code inchangé) : `0f35133d857c86db9b7abe8bd3571c1a4925fa9f7d02fd0e8315ff04e71a0177`
  - 1.0.1 (depuis 2584f18f) : `a05cc05e4c481a77980e8b6e910e49a374c2bc8746d9a8ac549b605fadd019d6`
- Dépôt passé en **public** avec l'accord de l'utilisateur.
- Supprimés avec son accord : `.freebuff/` et `~/Library/Application Support/Lemon Studio` (réglages déjà
  copiés à l'identique dans `GreenLemonStudio`). `GLStudio-sauvegarde` n'a pas été touché.

## IA d'Apple (11/12/2026)
- Nouveau fournisseur `os_ai::apple::AppleProvider` : le modèle d'Apple Intelligence (FoundationModels, macOS 26,
  Apple silicon) via un petit programme Swift, `crates/os-ai/swift/glstudio-apple-ai.swift`, compilé par
  `crates/os-ai/build.rs` (simple avertissement s'il ne peut pas l'être). JSON sur stdin/stdout, délai max 240 s,
  messages d'erreur en français (modèle absent, Apple Intelligence désactivée, pattern trop long).
- Le modèle (fenêtre d'environ 4096 jetons) écrit une esquisse (accords, motif, rythme) que le code développe en
  notes ; Variation, Continuer et Harmoniser reçoivent directement les notes (pattern court).
- Assistant (Cmd+I) : **Apple (local)** est le choix par défaut sur Mac, sauf si Ollama, ou Claude avec une clé
  enregistrée, a servi la dernière fois. Pas de champ modèle ni clé pour Apple.
- `bundle-app` copie et signe le programme d'aide dans `Contents/MacOS`.
- Test réel (`cargo test -p os-ai -- --ignored live_apple`) réussi sur ce Mac : 10 à 20 s par génération.
