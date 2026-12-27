---
title: "chips"
slug: components/chips
description: "Filters or tabs: P-Rust `chips`"
---

Shows a row of choices. Each `chip` says whether it is selected and which message it sends.

```rust
chips([
    chip("All", self.tab == 0, Msg::Tab(0)),
    chip("Fruit", self.tab == 1, Msg::Tab(1)),
    chip("Bread", self.tab == 2, Msg::Tab(2)),
]),
```

<figure class="demo flat" data-app="components" data-page="chips"><img src="../../img/components/chips.webp" alt="Filters or tabs" width="390" height="76"><figcaption>The code above, running.</figcaption></figure>

| Option | What it does |
|---|---|
| `.lines()` | turns the row into underlined tabs |
| `.swipe()` | lets the user swipe the page to change tab |
