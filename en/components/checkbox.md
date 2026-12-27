---
title: "checkbox"
slug: components/checkbox
description: "A box to tick: P-Rust `checkbox`"
---

The whole row can be tapped. For a task that also opens, use `item`.

```rust
checkbox("I accept the conditions", self.on).on_toggle(Msg::Switch),
```

<figure class="demo flat" data-app="components" data-page="checkbox"><img src="../../img/components/checkbox.webp" alt="A box to tick" width="390" height="88"><figcaption>The code above, running.</figcaption></figure>

| Option | What it does |
|---|---|
| `.on_toggle(msg)` | sends a message on tap |
