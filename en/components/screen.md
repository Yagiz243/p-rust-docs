---
title: "screen"
slug: components/screen
description: "A screen: P-Rust `screen`"
---

`view` always returns a screen: a title and its content.

```rust
"screen" => screen("Mango", [text("Ripe, sweet and juicy.")])
    .subtitle("1,500 FC each")
    .on_back(Msg::Go(None))
    .action(Icon::FavoriteOutline, "Add to favourites", Msg::Like)
    .footer([button("Add to the cart").primary().on_click(Msg::Save)]),
```

<figure class="demo flat" data-app="components" data-page="screen"><img src="../../img/components/screen.webp" alt="A screen" width="390" height="520"><figcaption>The code above, running.</figcaption></figure>

| Option | What it does |
|---|---|
| `.subtitle("text")` | line under the title |
| `.on_back(msg)` | back arrow, and back gesture of the phone |
| `.action(icon, label, msg)` | button on the right of the title |
| `.footer([..])` | area that stays visible at the bottom |
| `.header([..])` | replaces the title with your components |
| `.cover(art)` | large drawing instead of the title bar |
| `.on_refresh(msg)` | sends a message when the page is pulled down |
