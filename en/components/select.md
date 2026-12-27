---
title: "select"
slug: components/select
description: "One choice in a list: P-Rust `select`"
---

Opens a list and gives the number of the choice, starting at 0. `None` means nothing is chosen.

```rust
select("City", ["Kinshasa", "Matadi", "Goma"], self.city).on_select(Msg::City),
```

<figure class="demo flat" data-app="components" data-page="select"><img src="../../img/components/select.webp" alt="One choice in a list" width="390" height="110"><figcaption>The code above, running.</figcaption></figure>

| Option | What it does |
|---|---|
| `.on_select(Msg::City)` | receives the number of the choice |
| `.placeholder("Choose a city")` | text shown before any choice |
