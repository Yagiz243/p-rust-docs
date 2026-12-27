---
title: "tag"
slug: components/tag
description: "A small label: P-Rust `tag`"
---

Shows a short status: paid, late, new.

```rust
tag("Paid"),
tag("Late").tint(Color(0xc2410c)),
tag("Kinshasa").icon(Icon::Place),
```

<figure class="demo flat" data-app="components" data-page="tag"><img src="../../img/components/tag.webp" alt="A small label" width="390" height="55"><figcaption>The code above, running.</figcaption></figure>

| Option | What it does |
|---|---|
| `.tint(color)` | changes the colour |
| `.icon(Icon::Place)` | puts an icon before the text |
