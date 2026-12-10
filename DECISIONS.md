# Décisions

| Date | Décision | Raison |
|---|---|---|
| 10/12/2026 | Disque de travail : disque secondaire externe | Le projet vit hors du disque système. |
| 10/12/2026 | Compte GitHub : `overclocker972` (lu depuis `gh auth status`) ; bundle id prévu `com.overclocker972.glstudio` | Remplace `[TON_PSEUDO_GITHUB]`. |
| 10/12/2026 | Identité git du dépôt : `overclocker972` avec l'adresse « noreply » de GitHub | Aucune adresse e-mail personnelle dans l'historique (règle 6). |
| 10/12/2026 | Tests sans fenêtre via le control plane (`--serve`) et `--render`, avec `OPENSTUDIO_USER_DIR` pointant vers un dossier temporaire | Tests reproductibles, sans rien écrire dans `~/Library`. |
| 10/12/2026 | L'IA passera par les commandes du control plane (`control_ui::apply`) au lieu de modifier le modèle directement | Une seule étape d'annulation, validation et ids déjà gérés, aucun contact avec le thread audio. |
