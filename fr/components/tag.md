---
title: "tag"
slug: components/tag
description: "Une petite étiquette: P-Rust `tag`"
---

Affiche un état en un mot : payé, en retard, nouveau.

```rust
tag("Paid"),
tag("Late").tint(Color(0xc2410c)),
tag("Kinshasa").icon(Icon::Place),
```

<figure class="demo flat" data-app="components" data-page="tag"><img src="../../img/components/tag.webp" alt="Une petite étiquette" width="390" height="55"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>

| Option | Ce que ça fait |
|---|---|
| `.tint(color)` | change la couleur |
| `.icon(Icon::Place)` | met une icône devant |
