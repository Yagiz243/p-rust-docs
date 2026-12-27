---
title: "button"
slug: components/button
description: "Un bouton: P-Rust `button`"
---

Envoie un message quand on le touche. Sans `on_click`, il est désactivé.

```rust
button("Save").primary().on_click(Msg::Save),
button("Not now").on_click(Msg::Save),
button("Follow").small().solid().on_click(Msg::Save),
button("Send").icon(Icon::Send).on_click(Msg::Save),
button("Disabled"),
```

<figure class="demo flat" data-app="components" data-page="button"><img src="../../img/components/button.webp" alt="Un bouton" width="390" height="352"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>

| Option | Ce que ça fait |
|---|---|
| `.primary()` | met en avant l'action principale de la page |
| `.solid()` | le remplit avec la couleur du texte |
| `.plain()` | retire le fond et la bordure |
| `.small()` | lui donne la largeur de son texte |
| `.icon(Icon::Send)` | met une icône devant |
