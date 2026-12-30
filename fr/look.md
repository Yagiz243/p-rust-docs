---
title: "Couleurs et onglets"
slug: look
description: "Change les couleurs, les formes et les onglets d'une application en Rust faite avec P-Rust."
---

## Choisir l'allure

Deux fonctions de `impl App` changent toute l'application. `theme` donne les couleurs, `look` donne la forme :

```rust
fn theme(&self) -> Theme {
    Theme {
        light: Palette { background: Color(0xf4f6f3), surface: Color(0xffffff), text: Color(0x18231f), accent: Color(0x2f5d50), on_accent: Color(0xffffff) },
        dark: Palette { background: Color(0x101614), surface: Color(0x19211e), text: Color(0xf1f5f2), accent: Color(0x8fd0b8), on_accent: Color(0x10211b) },
        radius: 20,
        font: Font::Sans,
    }
}

fn look(&self) -> Look {
    Look { pill: true, glass: true, outline: true, compact: true, ..Default::default() }
}
```

| Réglage de `Look` | Effet |
|---|---|
| `pill` | boutons arrondis en pilule |
| `glass` | menu qui flotte en bas de l'écran |
| `outline` | fines bordures à la place des ombres |
| `compact` | textes et espaces plus petits |
| `system_font` | police du téléphone à la place de Figtree |
| `dark` | `Some(true)` force le sombre, `Some(false)` le clair, `None` suit le téléphone |
| `button` | couleurs des boutons principaux : `Some((fond, texte))` |

## Des onglets qu'on balaie

`chips` devient une rangée d'onglets avec `lines`. Ajoute `swipe`, et la page se balaie vers la gauche ou la droite pour
passer à l'onglet voisin, sur le web, Android et iPhone :

```rust
screen("Accueil", [
    chips([
        chip("Fil", self.onglet == 0, Msg::Onglet(0)),
        chip("Vidéos", self.onglet == 1, Msg::Onglet(1)),
    ]).lines().swipe(),
    // le contenu de l'onglet choisi
])
```

Le balayage envoie le message de l'onglet voisin, comme si on l'avait touché. Quand le doigt se pose sur une rangée qui
défile, des photos à faire glisser ou une carte, c'est elle qui bouge, pas la page. Mets `swipe` sur une seule rangée par
écran.
