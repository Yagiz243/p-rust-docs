---
title: "Tu ne connais pas Rust ?"
slug: rust
description: "Tu débutes en Rust ? Le peu qu'il faut savoir pour commencer une application avec P-Rust."
---

Une application P-Rust s'écrit en Rust : il n'y a pas encore de façon de s'en passer. Mais il en faut peu pour commencer.

**1. Pars d'un modèle.** Crée une application avec `--template shop`, puis change les textes, les prix et les couleurs
dans `src/lib.rs`. Relance `p-rust run web` après chaque changement.

**2. Fais-toi aider par une IA.** Chaque nouveau projet contient `AGENTS.md`, un résumé de P-Rust fait pour les assistants.
Donne-lui ce fichier et ton `src/lib.rs`, puis demande par exemple : « Ajoute une page Contacts dans la barre du bas. »
Relis, puis lance `cargo test` et `p-rust run web`.

**3. Apprends le nécessaire.** Pour une application P-Rust, ces notions suffisent au début :

- les textes et les nombres : `String`, `i32`, `bool`
- les groupes de données : `struct` et `Vec`
- les choix : `enum`, `match` et `if`
- les valeurs absentes : `Option`

Les parties difficiles de Rust, comme les durées de vie ou les threads, ne servent presque jamais ici. Le
[livre de Rust](https://jimskapt.github.io/rust-book-fr/) existe en français : les chapitres 1 à 6 et 8 couvrent cette liste.
