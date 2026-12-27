---
title: "chips"
slug: components/chips
description: "Des filtres ou des onglets: P-Rust `chips`"
---

Montre une rangée de choix. Chaque `chip` dit s'il est choisi et quel message il envoie.

```rust
chips([
    chip("All", self.tab == 0, Msg::Tab(0)),
    chip("Fruit", self.tab == 1, Msg::Tab(1)),
    chip("Bread", self.tab == 2, Msg::Tab(2)),
]),
```

<figure class="demo flat" data-app="components" data-page="chips"><img src="../../img/components/chips.webp" alt="Des filtres ou des onglets" width="390" height="76"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>

| Option | Ce que ça fait |
|---|---|
| `.lines()` | transforme la rangée en onglets soulignés |
| `.swipe()` | permet de balayer la page pour changer d'onglet |
