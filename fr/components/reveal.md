---
title: "reveal"
slug: components/reveal
description: "Du contenu qui s'ouvre et se referme: P-Rust `reveal`"
---

Garde-le dans la vue même fermé : c'est ce qui permet de l'animer.

```rust
switch("Round trip", self.open).on_toggle(Msg::Open(!self.open)),
reveal(self.open, [date_field("Return day", &self.day).on_input(Msg::Day)]),
```

<figure class="demo flat" data-app="components" data-page="reveal"><img src="../../img/components/reveal.webp" alt="Du contenu qui s'ouvre et se referme" width="390" height="186"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>
