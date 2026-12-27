---
title: "select"
slug: components/select
description: "Un choix dans une liste: P-Rust `select`"
---

Ouvre une liste et donne le numéro du choix, à partir de 0. `None` veut dire que rien n'est choisi.

```rust
select("City", ["Kinshasa", "Matadi", "Goma"], self.city).on_select(Msg::City),
```

<figure class="demo flat" data-app="components" data-page="select"><img src="../../img/components/select.webp" alt="Un choix dans une liste" width="390" height="110"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>

| Option | Ce que ça fait |
|---|---|
| `.on_select(Msg::City)` | reçoit le numéro du choix |
| `.placeholder("Choose a city")` | texte montré avant le choix |
