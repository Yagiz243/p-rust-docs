---
title: "loading"
slug: components/loading
description: "A waiting indicator: P-Rust `loading`"
---

Shows that something is coming, for example while a request runs.

```rust
loading(),
```

<figure class="demo flat" data-app="components" data-page="loading"><img src="../../img/components/loading.webp" alt="A waiting indicator" width="390" height="75"><figcaption>The code above, running.</figcaption></figure>

| Option | What it does |
|---|---|
| `.on_seen(msg)` | sends a message when it appears on screen, to load more of a list |
