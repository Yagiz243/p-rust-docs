---
title: "pin_map, map"
slug: components/pin_map
description: "Une carte avec des points: P-Rust `pin_map`"
---

Affiche une carte assez large pour tous les points. On la déplace et on l'agrandit. Il faut Internet. Pour un seul lieu, `map(latitude, longitude)` suffit.

```rust
pin_map([
    pin(-4.325, 15.322, "Studio", self.picked == Some(0), Msg::Pick(0)),
    pin(-4.350, 15.270, "Hall", self.picked == Some(1), Msg::Pick(1)),
])
.height(300),
```

<figure class="demo flat" data-app="components" data-page="pin_map"><img src="../../img/components/pin_map.webp" alt="Une carte avec des points" width="390" height="336"><figcaption>Une carte de l'exemple <code>showcase</code>, sur iPhone.</figcaption></figure>

| Option | Ce que ça fait |
|---|---|
| `.height(300)` | hauteur de la carte |
