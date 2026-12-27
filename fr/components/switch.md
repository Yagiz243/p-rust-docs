---
title: "switch"
slug: components/switch
description: "Un interrupteur: P-Rust `switch`"
---

Montre un réglage qui change tout de suite. Pour accepter des conditions dans un formulaire, prends `checkbox`.

```rust
switch("Notifications", self.on).on_toggle(Msg::Switch),
```

<figure class="demo flat" data-app="components" data-page="switch"><img src="../../img/components/switch.webp" alt="Un interrupteur" width="390" height="88"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>

| Option | Ce que ça fait |
|---|---|
| `.on_toggle(msg)` | envoie un message quand on le touche |
