---
title: "search_bar"
slug: components/search_bar
description: "Une grande barre de recherche: P-Rust `search_bar`"
---

Ressemble à un champ, mais le toucher envoie un message : ouvre là ta page de recherche.

```rust
search_bar("What are you looking for?", "Kinshasa, any date").on_click(Msg::Save),
```

<figure class="demo flat" data-app="components" data-page="search_bar"><img src="../../img/components/search_bar.webp" alt="Une grande barre de recherche" width="390" height="84"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>

| Option | Ce que ça fait |
|---|---|
| `.on_click(msg)` | envoie un message quand on le touche |
