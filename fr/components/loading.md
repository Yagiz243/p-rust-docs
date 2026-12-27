---
title: "loading"
slug: components/loading
description: "Un indicateur d'attente: P-Rust `loading`"
---

Montre que quelque chose arrive, par exemple pendant une requête.

```rust
loading(),
```

<figure class="demo flat" data-app="components" data-page="loading"><img src="../../img/components/loading.webp" alt="Un indicateur d'attente" width="390" height="75"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>

| Option | Ce que ça fait |
|---|---|
| `.on_seen(msg)` | envoie un message quand il apparaît à l'écran, pour charger la suite d'une liste |
