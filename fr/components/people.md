---
title: "people"
slug: components/people
description: "Plusieurs personnes: P-Rust `people`"
---

Affiche de petites photos qui se chevauchent et une phrase. Chaque personne est une photo, qui peut manquer, et un nom.

```rust
people([(Some(photo(1)), "Awa".into()), (Some(photo(2)), "Ben".into()), (None, "Chris".into())], "with Awa and 2 others"),
```

<figure class="demo flat" data-app="components" data-page="people"><img src="../../img/components/people.webp" alt="Plusieurs personnes" width="390" height="52"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>

| Option | Ce que ça fait |
|---|---|
| `.on_click(msg)` | envoie un message quand on les touche |
