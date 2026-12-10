# Bugs

Gravité : 1 = plantage ou perte de données, 2 = son incorrect ou latence, 3 = fonction cassée, 4 = défaut
d'interface, 5 = mineur. Les numéros `#…` renvoient aux issues du dépôt d'origine.

| N° | Description | Reproduire | Gravité | Fichier | Statut |
|---|---|---|---|---|---|
| B1 | **Notes bloquées et charge audio qui grimpe (#507)** : un pas du channel rack sur un instrument hébergé (Lemon Trio, Surge XT…) n'avait jamais de note-off avant la fin du morceau. Les voix s'empilaient jusqu'à la limite de 256 : notes qui ne s'arrêtent pas, charge CPU qui monte, son qui continue après Stop, et l'issue signale aussi un plantage à la fermeture. | Canal Lemon Trio, pas `-*-*-*-*`, lire en boucle | 1 | `crates/os-engine/src/engine.rs` (`start_trigger`) | **Corrigé** : un pas est relâché après un pas. Tests `looping_steps_never_pile_up_held_notes` (échoue sur l'ancien code : « 24 notes on, 0 off ») et `a_step_on_an_instrument_is_released_after_one_step`. Rendu réel : son puis silence à chaque double croche, identique en mesure 1 et en mesure 16. |
| B2 | **Dépendances vulnérables** : `serde_json` 1.0.151 (RUSTSEC-2026-0650 : débordement de pile sur une entrée non fiable, alors que le control plane lit du JSON depuis un socket ; RUSTSEC-2026-0649 ; RUSTSEC-2026-0659), `url` 2.5.8 (RUSTSEC-2026-0592), `rustix` 1.1.5 et `tokio` 1.53.2 | `cargo audit` | 2 | `Cargo.lock` | **Corrigé** : serde_json 1.0.157, url 2.5.9, rustix 1.1.6, tokio 1.54.1. Plus aucune vulnérabilité. Les 21 avertissements restants (crates non maintenues ou « unsound », sans correctif) sont détaillés dans DECISIONS.md. |
