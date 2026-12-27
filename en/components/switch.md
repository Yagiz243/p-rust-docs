---
title: "switch"
slug: components/switch
description: "An on/off setting: P-Rust `switch`"
---

Shows a setting that takes effect at once. To accept conditions in a form, use `checkbox`.

```rust
switch("Notifications", self.on).on_toggle(Msg::Switch),
```

<figure class="demo flat" data-app="components" data-page="switch"><img src="../../img/components/switch.webp" alt="An on/off setting" width="390" height="88"><figcaption>The code above, running.</figcaption></figure>

| Option | What it does |
|---|---|
| `.on_toggle(msg)` | sends a message on tap |
