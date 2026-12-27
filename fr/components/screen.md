---
title: "screen"
slug: components/screen
description: "Un écran: P-Rust `screen`"
---

`view` rend toujours un écran : un titre et son contenu.

```rust
"screen" => screen("Mango", [text("Ripe, sweet and juicy.")])
    .subtitle("1,500 FC each")
    .on_back(Msg::Go(None))
    .action(Icon::FavoriteOutline, "Add to favourites", Msg::Like)
    .footer([button("Add to the cart").primary().on_click(Msg::Save)]),
```

<figure class="demo flat" data-app="components" data-page="screen"><img src="../../img/components/screen.webp" alt="Un écran" width="390" height="520"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>

| Option | Ce que ça fait |
|---|---|
| `.subtitle("text")` | ligne sous le titre |
| `.on_back(msg)` | flèche de retour, et geste retour du téléphone |
| `.action(icon, label, msg)` | bouton à droite du titre |
| `.footer([..])` | zone qui reste visible en bas |
| `.header([..])` | remplace le titre par tes composants |
| `.cover(art)` | grand dessin à la place de la barre de titre |
| `.on_refresh(msg)` | envoie un message quand on tire la page vers le bas |
