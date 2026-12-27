---
title: "list, item"
slug: components/list
description: "Une liste à cocher: P-Rust `list`"
---

Contient des lignes `item` : une case à cocher et un titre qu'on peut ouvrir.

```rust
list([
    item("Install Rust", true).on_toggle(Msg::Switch).on_click(Msg::Save),
    item("Write my first app", self.on).on_toggle(Msg::Switch).on_click(Msg::Save),
]),
```

<figure class="demo flat" data-app="components" data-page="list"><img src="../../img/components/list.webp" alt="Une liste à cocher" width="390" height="158"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>

| Option | Ce que ça fait |
|---|---|
| `.on_toggle(msg)` | sur `item` : message de la case |
| `.on_click(msg)` | sur `item` : message du titre |
