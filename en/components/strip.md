---
title: "strip"
slug: components/strip
description: "A row that scrolls sideways: P-Rust `strip`"
---

The first argument is the width of each component.

```rust
strip(150, (1..=5).map(|n| photo_at(photo(n)).ratio(3.0, 4.0)).collect::<Vec<_>>()),
```

<figure class="demo flat" data-app="components" data-page="strip"><img src="../../img/components/strip.webp" alt="A row that scrolls sideways" width="390" height="230"><figcaption>The code above, running.</figcaption></figure>

| Option | What it does |
|---|---|
| `.paged()` | shows one component at a time, with a "1/3" counter |
