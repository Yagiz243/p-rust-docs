---
title: "slider"
slug: components/slider
description: "A slider: P-Rust `slider`"
---

Chooses a number between two limits. `on_change` gives an `f64`.

```rust
slider("Luggage", self.weight, 0.0..=40.0).step(5.0).unit("kg").on_change(Msg::Weight),
```

<figure class="demo flat" data-app="components" data-page="slider"><img src="../../img/components/slider.webp" alt="A slider" width="390" height="112"><figcaption>The code above, running.</figcaption></figure>

| Option | What it does |
|---|---|
| `.step(5.0)` | gap between two values, 1 by default |
| `.unit("kg")` | unit written after the value |
| `.on_change(Msg::Weight)` | receives the new value |
