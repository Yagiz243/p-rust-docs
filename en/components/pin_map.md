---
title: "pin_map, map"
slug: components/pin_map
description: "A map with points: P-Rust `pin_map`"
---

Shows a map wide enough for every point. The user moves and zooms it. It needs the Internet. For a single place, `map(latitude, longitude)` is enough.

```rust
pin_map([
    pin(-4.325, 15.322, "Studio", self.picked == Some(0), Msg::Pick(0)),
    pin(-4.350, 15.270, "Hall", self.picked == Some(1), Msg::Pick(1)),
])
.height(300),
```

<figure class="demo flat" data-app="components" data-page="pin_map"><img src="../../img/components/pin_map.webp" alt="A map with points" width="390" height="336"><figcaption>A map in the <code>showcase</code> example, on iPhone.</figcaption></figure>

| Option | What it does |
|---|---|
| `.height(300)` | height of the map |
