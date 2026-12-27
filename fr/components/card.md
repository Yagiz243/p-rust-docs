---
title: "card"
slug: components/card
description: "Un bloc sur son propre fond: P-Rust `card`"
---

Regroupe ce qui va ensemble. Avec `on_click`, toute la carte se touche.

```rust
card([text("Mango").style(Style::Heading), text("1,500 FC each")]).on_click(Msg::Save),
card([text("Fresh fruit").style(Style::Title), text("Until Sunday.")]).primary(),
card([text("Selected")]).chosen(),
```

<figure class="demo flat" data-app="components" data-page="card"><img src="../../img/components/card.webp" alt="Un bloc sur son propre fond" width="390" height="291"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>

| Option | Ce que ça fait |
|---|---|
| `.primary()` | met la carte en avant |
| `.chosen()` | la montre comme choisie |
| `.flat()` | retire le fond et le cadre |
| `.flush()` | laisse les photos et les vidéos toucher les bords |
