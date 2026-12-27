---
title: "picture"
slug: components/picture
description: "Un dessin: P-Rust `picture`"
---

Affiche un `Art`, un dessin fait de tracés SVG et d'ellipses. Il reste net à toutes les tailles et ne demande aucun fichier. Ici, `sun()` rend le dessin ci-dessous.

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

<figure class="demo flat" data-app="components" data-page="picture"><img src="../../img/components/picture.webp" alt="Un dessin" width="390" height="208"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>

| Option | Ce que ça fait |
|---|---|
| `.background(color)` | met un fond derrière |
| `.height(180)` | hauteur, ou `.size(64)` pour un carré |
