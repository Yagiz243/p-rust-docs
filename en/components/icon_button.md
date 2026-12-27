---
title: "icon_button"
slug: components/icon_button
description: "A round button with an icon: P-Rust `icon_button`"
---

Takes an icon and a label. The label is read by screen readers.

```rust
icon_button(Icon::Favorite, "Like").count(if self.liked { "13" } else { "12" }).active(self.liked).on_click(Msg::Like),
icon_button(Icon::Bell, "Notifications").dot(3).on_click(Msg::Save),
icon_button(Icon::Send, "Send").primary().on_click(Msg::Save),
```

<figure class="demo flat" data-app="components" data-page="icon_button"><img src="../../img/components/icon_button.webp" alt="A round button with an icon" width="390" height="74"><figcaption>The code above, running.</figcaption></figure>

| Option | What it does |
|---|---|
| `.count("12")` | writes a text beside it |
| `.dot(3)` | shows a red dot with a number |
| `.active(true)` | colours it, for a heart already tapped |
| `.primary()` | highlights it, `.plain()` removes the background |
