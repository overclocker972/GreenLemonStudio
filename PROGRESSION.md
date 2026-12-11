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
- Prochaine action : commit du nettoyage, puis suite de l'étape 3 (compléter BUGS.md avec les bugs ouverts du dépôt
  d'origine, en commençant par #488, suppression d'une piste du mixer sans effet).
