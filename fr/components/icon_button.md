---
title: "icon_button"
slug: components/icon_button
description: "Un bouton rond avec une icône: P-Rust `icon_button`"
---

Prend une icône et un libellé. Le libellé est lu par les lecteurs d'écran.

```rust
icon_button(Icon::Favorite, "Like").count(if self.liked { "13" } else { "12" }).active(self.liked).on_click(Msg::Like),
icon_button(Icon::Bell, "Notifications").dot(3).on_click(Msg::Save),
icon_button(Icon::Send, "Send").primary().on_click(Msg::Save),
```

<figure class="demo flat" data-app="components" data-page="icon_button"><img src="../../img/components/icon_button.webp" alt="Un bouton rond avec une icône" width="390" height="74"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>

| Option | Ce que ça fait |
|---|---|
| `.count("12")` | écrit un texte à côté |
| `.dot(3)` | montre une pastille rouge avec un nombre |
| `.active(true)` | le colore, pour un cœur déjà touché |
| `.primary()` | le met en avant, `.plain()` retire le fond |
