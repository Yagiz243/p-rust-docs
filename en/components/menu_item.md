---
title: "menu_item"
slug: components/menu_item
description: "A menu row: P-Rust `menu_item`"
---

Takes an icon, a label and a detail shown on the right. Leave the detail empty if you have none.

```rust
menu_item(Icon::Receipt, "My orders", 3).on_click(Msg::Save),
menu_item(Icon::Settings, "Settings", "").on_click(Msg::Save),
```

<figure class="demo flat" data-app="components" data-page="menu_item"><img src="../../img/components/menu_item.webp" alt="A menu row" width="390" height="164"><figcaption>The code above, running.</figcaption></figure>

| Option | What it does |
|---|---|
| `.on_click(msg)` | sends a message on tap |
