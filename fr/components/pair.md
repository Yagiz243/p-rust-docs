---
title: "pair"
slug: components/pair
description: "Un libellé et sa valeur: P-Rust `pair`"
---

Affiche un libellé à gauche et une valeur à droite. Plusieurs à la suite font un reçu.

```rust
pair("Subtotal", "12,000 FC"),
pair("Delivery", "2,000 FC"),
pair("Total", "14,000 FC").strong(),
```

<figure class="demo flat" data-app="components" data-page="pair"><img src="../../img/components/pair.webp" alt="Un libellé et sa valeur" width="390" height="136"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>

| Option | Ce que ça fait |
|---|---|
| `.strong()` | met la ligne en gras, pour un total |
