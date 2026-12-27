---
title: "photo_at, photo"
slug: components/photo_at
description: "Une photo d'Internet: P-Rust `photo_at`"
---

Affiche la photo d'une adresse. Pour une photo prise avec `ctx.take_photo`, prends `photo(&p)` : elle a les mêmes options.

```rust
photo_at(photo(3)).ratio(4.0, 3.0).overlay("Wedding", "12 photos").favorite(self.liked, Msg::Like),
row([
    photo_at(photo(1)).size(64).round().ring(true),
    photo_at("").size(64).round().fallback("Awa"),
]),
```

<figure class="demo flat" data-app="components" data-page="photo_at"><img src="../../img/components/photo_at.webp" alt="Une photo d'Internet" width="390" height="370"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>

| Option | Ce que ça fait |
|---|---|
| `.ratio(4.0, 3.0)` | forme de la photo, ou `.height(200)`, ou `.size(64)` |
| `.round()` | la coupe en rond, `.ring(true)` ajoute un anneau |
| `.fallback("Awa")` | montre la première lettre d'un nom quand la photo manque |
| `.overlay("Title", "detail")` | écrit en bas de la photo |
| `.favorite(yes, msg)` | pose un cœur dessus |
| `.on_click(msg)` | envoie un message quand on la touche, `.on_double(msg)` deux fois de suite |
