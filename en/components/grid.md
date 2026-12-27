---
title: "grid"
slug: components/grid
description: "A grid: P-Rust `grid`"
---

Places components in two columns, more on a large screen.

```rust
grid([
    card([text("128").style(Style::Title), text("followers")]),
    card([text("42").style(Style::Title), text("events")]),
]),
```

<figure class="demo flat" data-app="components" data-page="grid"><img src="../../img/components/grid.webp" alt="A grid" width="390" height="116"><figcaption>The code above, running.</figcaption></figure>

| Option | What it does |
|---|---|
| `.columns(3)` | changes the number of columns |
| `.tight()` | brings images almost together, like a gallery |
