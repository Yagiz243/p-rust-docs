---
title: "button"
slug: components/button
description: "A button: P-Rust `button`"
---

Sends a message on tap. Without `on_click`, it is disabled.

```rust
button("Save").primary().on_click(Msg::Save),
button("Not now").on_click(Msg::Save),
button("Follow").small().solid().on_click(Msg::Save),
button("Send").icon(Icon::Send).on_click(Msg::Save),
button("Disabled"),
```

<figure class="demo flat" data-app="components" data-page="button"><img src="../../img/components/button.webp" alt="A button" width="390" height="352"><figcaption>The code above, running.</figcaption></figure>

| Option | What it does |
|---|---|
| `.primary()` | highlights the main action of the page |
| `.solid()` | fills it with the text colour |
| `.plain()` | removes the background and the border |
| `.small()` | makes it as wide as its text |
| `.icon(Icon::Send)` | puts an icon before the text |
