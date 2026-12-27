---
title: "text"
slug: components/text
description: "Un texte: P-Rust `text`"
---

Affiche un texte ou un nombre.

```rust
text("Kinshasa").style(Style::Title),
text("The capital sits on the south bank of the river."),
text("Updated this morning").style(Style::Caption),
text("No connection").style(Style::Error),
text("Awa").style(Style::Heading).verified(true),
```

<figure class="demo flat" data-app="components" data-page="text"><img src="../../img/components/text.webp" alt="Un texte" width="390" height="224"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>

| Option | Ce que ça fait |
|---|---|
| `.style(Style::Title)` | la taille : `Display`, `Title`, `Heading`, `Body`, `Caption` ou `Error` |
| `.center()` | centre le texte |
| `.one_line()` | coupe après une ligne, `.max_lines(n)` après plusieurs |
| `.accent()` | prend la couleur d'accent, `.tint(color)` une autre couleur |
| `.icon(Icon::Place)` | met une icône devant |
| `.verified(true)` | ajoute un badge, `.badges([..])` plusieurs badges de couleur |
| `.on_click(msg)` | envoie un message quand on le touche |
