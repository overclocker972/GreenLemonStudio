# Progression de GreenLemonStudio

## Étape 1 — Suppression de l'application installée (10/12/2026)
- Supprimé : `App/Lemon Studio Nightly.app` (43 Mo) sur le disque secondaire et
  `~/Library/Application Support/Lemon Studio` (3 Mo : réglages, cache des plugins, programme de mise à jour).
- Pas d'autre trace (Preferences, Caches, Saved Application State, ~/.config).
- `com.lemon.lvoverseas` (CapCut) a été laissé : il n'a aucun rapport avec Lemon Studio.
- Le dossier `GLStudio-sauvegarde`, à la racine du disque, n'a pas pu être supprimé automatiquement (une sécurité
  bloque les suppressions à la racine d'un disque) : à supprimer à la main.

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
