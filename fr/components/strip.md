---
title: "strip"
slug: components/strip
description: "Une rangée qui défile: P-Rust `strip`"
---

Le premier argument est la largeur de chaque composant.

```rust
strip(150, (1..=5).map(|n| photo_at(photo(n)).ratio(3.0, 4.0)).collect::<Vec<_>>()),
```

<figure class="demo flat" data-app="components" data-page="strip"><img src="../../img/components/strip.webp" alt="Une rangée qui défile" width="390" height="230"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>

| Option | Ce que ça fait |
|---|---|
| `.paged()` | montre un composant à la fois, avec un compteur « 1/3 » |
