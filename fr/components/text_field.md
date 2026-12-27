---
title: "text_field"
slug: components/text_field
description: "Un champ de texte: P-Rust `text_field`"
---

Garde le texte dans l'état, et rends-le dans le deuxième argument. `on_input` envoie tout le texte à chaque lettre : `Msg::Name(String)` donne `.on_input(Msg::Name)`.

```rust
text_field("Name", &self.name).placeholder("Awa").on_input(Msg::Name).on_submit(Msg::Save),
text_field("Password", "").password().on_input(Msg::Name),
text_field("Message", "").multiline().on_input(Msg::Name),
```

<figure class="demo flat" data-app="components" data-page="text_field"><img src="../../img/components/text_field.webp" alt="Un champ de texte" width="390" height="374"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>

| Option | Ce que ça fait |
|---|---|
| `.on_submit(msg)` | envoie un message avec la touche Entrée |
| `.placeholder("Awa")` | montre un exemple tant que le champ est vide |
| `.password()` | cache le texte et ajoute un bouton Afficher |
| `.multiline()` | permet plusieurs lignes |
| `.icon(Icon::Search)` | met une icône au début |
