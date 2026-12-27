---
title: "checkbox"
slug: components/checkbox
description: "Une case à cocher: P-Rust `checkbox`"
---

Toute la ligne se touche. Pour une tâche qu'on peut aussi ouvrir, prends `item`.

```rust
checkbox("I accept the conditions", self.on).on_toggle(Msg::Switch),
```

<figure class="demo flat" data-app="components" data-page="checkbox"><img src="../../img/components/checkbox.webp" alt="Une case à cocher" width="390" height="88"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>

| Option | Ce que ça fait |
|---|---|
| `.on_toggle(msg)` | envoie un message quand on la touche |
