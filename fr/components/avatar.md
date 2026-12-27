---
title: "avatar"
slug: components/avatar
description: "Les initiales d'une personne: P-Rust `avatar`"
---

Affiche un rond avec les initiales d'un nom. Pour une photo, prends `photo_at(url).round()`.

```rust
row([avatar("Awa Mbala"), text("Awa Mbala").style(Style::Heading)]),
```

<figure class="demo flat" data-app="components" data-page="avatar"><img src="../../img/components/avatar.webp" alt="Les initiales d'une personne" width="390" height="92"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>
