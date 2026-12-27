---
title: "menu_item"
slug: components/menu_item
description: "Une ligne de menu: P-Rust `menu_item`"
---

Prend une icône, un libellé et un détail affiché à droite. Laisse le détail vide s'il n'y en a pas.

```rust
menu_item(Icon::Receipt, "My orders", 3).on_click(Msg::Save),
menu_item(Icon::Settings, "Settings", "").on_click(Msg::Save),
```

<figure class="demo flat" data-app="components" data-page="menu_item"><img src="../../img/components/menu_item.webp" alt="Une ligne de menu" width="390" height="164"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>

| Option | Ce que ça fait |
|---|---|
| `.on_click(msg)` | envoie un message quand on le touche |
