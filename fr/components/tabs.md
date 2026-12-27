---
title: ".tabs"
slug: components/tabs
description: "Le menu du bas: P-Rust `tabs`"
---

Chaque `tab` a un nom, une icône, dit s'il est choisi, et a son message. Sur un grand écran, le menu passe sur le côté.

```rust
"tabs" => screen("Home", [text("The content of the selected tab.")]).tabs([
    tab("Home", Icon::Home, self.tab == 0, Msg::Tab(0)),
    tab("Messages", Icon::Chat, self.tab == 1, Msg::Tab(1)).badge(2),
    tab("Profile", Icon::Person, self.tab == 2, Msg::Tab(2)),
]),
```

<figure class="demo flat" data-app="components" data-page="tabs"><img src="../../img/components/tabs.webp" alt="Le menu du bas" width="390" height="520"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>

| Option | Ce que ça fait |
|---|---|
| `.badge(2)` | sur `tab` : nombre sur l'icône, rien pour 0 |
