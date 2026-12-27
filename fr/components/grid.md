---
title: "grid"
slug: components/grid
description: "Une grille: P-Rust `grid`"
---

Range les composants en deux colonnes, plus sur un grand écran.

```rust
grid([
    card([text("128").style(Style::Title), text("followers")]),
    card([text("42").style(Style::Title), text("events")]),
]),
```

<figure class="demo flat" data-app="components" data-page="grid"><img src="../../img/components/grid.webp" alt="Une grille" width="390" height="116"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>

| Option | Ce que ça fait |
|---|---|
| `.columns(3)` | change le nombre de colonnes |
| `.tight()` | colle presque les images, comme une galerie |
