---
title: "list, item"
slug: components/list
description: "A list to tick: P-Rust `list`"
---

Holds `item` rows: a box to tick and a title that can be opened.

```rust
list([
    item("Install Rust", true).on_toggle(Msg::Switch).on_click(Msg::Save),
    item("Write my first app", self.on).on_toggle(Msg::Switch).on_click(Msg::Save),
]),
```

<figure class="demo flat" data-app="components" data-page="list"><img src="../../img/components/list.webp" alt="A list to tick" width="390" height="158"><figcaption>The code above, running.</figcaption></figure>

| Option | What it does |
|---|---|
| `.on_toggle(msg)` | on `item`: message of the box |
| `.on_click(msg)` | on `item`: message of the title |
