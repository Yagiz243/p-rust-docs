---
title: ".tabs"
slug: components/tabs
description: "The bottom menu: P-Rust `tabs`"
---

Each `tab` has a name, an icon, whether it is selected, and its message. On a large screen, the menu moves to the side.

```rust
"tabs" => screen("Home", [text("The content of the selected tab.")]).tabs([
    tab("Home", Icon::Home, self.tab == 0, Msg::Tab(0)),
    tab("Messages", Icon::Chat, self.tab == 1, Msg::Tab(1)).badge(2),
    tab("Profile", Icon::Person, self.tab == 2, Msg::Tab(2)),
]),
```

<figure class="demo flat" data-app="components" data-page="tabs"><img src="../../img/components/tabs.webp" alt="The bottom menu" width="390" height="520"><figcaption>The code above, running.</figcaption></figure>

| Option | What it does |
|---|---|
| `.badge(2)` | on `tab`: number on the icon, nothing for 0 |
