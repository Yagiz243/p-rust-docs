---
title: "Installer et première application"
slug: start
description: "Installe P-Rust et lance ta première application en Rust sur Android, iPhone, le web ou un ordinateur."
---

## Installer

1. Installe Rust depuis [rustup.rs](https://rustup.rs).
2. Installe l'outil :

   ```
   cargo install --git https://github.com/Yagiz243/p-rust p-rust-cli
   ```

C'est tout pour essayer une application dans le navigateur. Pour fabriquer un APK sur ton ordinateur, installe
aussi [Android Studio](https://developer.android.com/studio), puis dans **SDK Manager > SDK Tools** coche
**NDK (Side by side)**. La commande `p-rust doctor` dit ce qui manque.

## Créer une application

```
p-rust new mon-app
cd mon-app
p-rust run web        # dans le navigateur
p-rust run android    # sur un téléphone branché ou un émulateur
p-rust run windows    # dans une fenêtre, sur un PC
p-rust run linux      # dans une fenêtre, sur Linux
p-rust run mac        # dans une fenêtre, sur un Mac
p-rust run ios        # dans le simulateur d'iPhone, sur un Mac
```

Pour partir d'une application déjà faite, ajoute `--template` : `counter` (compteur), `todo` (tâches), `shop` (boutique), `booking` (formulaire) ou `phone` (téléphone).

```
p-rust new ma-boutique --template shop
```

Le nom affiché, l'identifiant et la couleur de l'icône se règlent dans `Cargo.toml`, sous `[package.metadata.p-rust]`.
P-Rust écrit lui-même quelques mots, comme « Retour » et « Afficher », en français ou en anglais selon l'appareil. Ajoute
`language = "fr"` pour les avoir toujours en français. L'outil et les modèles, eux, sont en anglais.

## Comprendre le code

Une application a trois parties. Voici un compteur complet :

```rust
use p_rust::*;

// 1. The state: what the app remembers.
#[derive(Default)]
struct Counter { total: i32 }

// 2. The messages: what can happen.
#[derive(Clone)]
enum Msg { Add }

impl App for Counter {
    type Msg = Msg;

    // A message arrives: change the state.
    fn update(&mut self, msg: Msg, _ctx: &mut Ctx<Msg>) {
        match msg {
            Msg::Add => self.total += 1,
        }
    }

    // 3. The screen, described from the state.
    fn view(&self) -> Widget<Msg> {
        screen("Counter", [
            text(self.total).style(Style::Display),
            button("Add").primary().on_click(Msg::Add),
        ])
    }
}

export_app!(Counter);
```

<figure class="demo" data-app="counter"><img src="../img/counter.webp" alt="L'application compteur" width="390" height="660"><figcaption>C'est l'application ci-dessus, en Rust.</figcaption></figure>

Après chaque message, P-Rust appelle `view` et met l'écran à jour. Pour changer de page, garde la page active dans
l'état et choisis l'écran avec `match`. Chaque composant a son image et son code dans
[Composants](components.html).
