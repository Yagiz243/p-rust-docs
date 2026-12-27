---
title: "pair"
slug: components/pair
description: "A label and its value: P-Rust `pair`"
---

Shows a label on the left and a value on the right. Several in a row make a receipt.

```rust
pair("Subtotal", "12,000 FC"),
pair("Delivery", "2,000 FC"),
pair("Total", "14,000 FC").strong(),
```

<figure class="demo flat" data-app="components" data-page="pair"><img src="../../img/components/pair.webp" alt="A label and its value" width="390" height="136"><figcaption>The code above, running.</figcaption></figure>

| Option | What it does |
|---|---|
| `.strong()` | makes the row bold, for a total |
