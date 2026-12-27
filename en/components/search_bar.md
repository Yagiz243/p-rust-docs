---
title: "search_bar"
slug: components/search_bar
description: "A large search bar: P-Rust `search_bar`"
---

Looks like a field, but a tap sends a message: open your search page there.

```rust
search_bar("What are you looking for?", "Kinshasa, any date").on_click(Msg::Save),
```

<figure class="demo flat" data-app="components" data-page="search_bar"><img src="../../img/components/search_bar.webp" alt="A large search bar" width="390" height="84"><figcaption>The code above, running.</figcaption></figure>

| Option | What it does |
|---|---|
| `.on_click(msg)` | sends a message on tap |
