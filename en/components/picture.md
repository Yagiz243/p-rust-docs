---
title: "picture"
slug: components/picture
description: "A drawing: P-Rust `picture`"
---

Shows an `Art`, a drawing made of SVG paths and ellipses. It stays sharp at any size and needs no file. Here `sun()` returns the drawing below.

```rust
picture(sun()).background(Color(0xd3eaf4)).height(180),
```

```rust
Art {
    width: 100.0,
    height: 60.0,
    shapes: vec![
        Shape::ellipse(50.0, 34.0, 18.0, 18.0, 0xffb42e),
        Shape::path("M0 44 C25 34 40 54 60 46 C78 39 90 46 100 42 L100 60 L0 60 Z", 0x3a9a5b),
    ],
}
```

<figure class="demo flat" data-app="components" data-page="picture"><img src="../../img/components/picture.webp" alt="A drawing" width="390" height="208"><figcaption>The code above, running.</figcaption></figure>

| Option | What it does |
|---|---|
| `.background(color)` | puts a background behind it |
| `.height(180)` | height, or `.size(64)` for a square |
