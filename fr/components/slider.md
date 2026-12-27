---
title: "slider"
slug: components/slider
description: "Un curseur: P-Rust `slider`"
---

Choisit un nombre entre deux limites. `on_change` donne un `f64`.

```rust
slider("Luggage", self.weight, 0.0..=40.0).step(5.0).unit("kg").on_change(Msg::Weight),
```

<figure class="demo flat" data-app="components" data-page="slider"><img src="../../img/components/slider.webp" alt="Un curseur" width="390" height="112"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>

| Option | Ce que ça fait |
|---|---|
| `.step(5.0)` | écart entre deux valeurs, 1 par défaut |
| `.unit("kg")` | unité écrite après la valeur |
| `.on_change(Msg::Weight)` | reçoit la nouvelle valeur |
