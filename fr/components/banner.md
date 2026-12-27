---
title: "banner"
slug: components/banner
description: "Le haut d'un profil: P-Rust `banner`"
---

Affiche une grande couverture avec une photo ronde par-dessus. Sans photo, elle montre la première lettre du nom.

```rust
banner(Some(&photo(4)), Some(&photo(1)), "Awa Decor"),
text("Awa Decor").style(Style::Title).verified(true),
```

<figure class="demo flat" data-app="components" data-page="banner"><img src="../../img/components/banner.webp" alt="Le haut d'un profil" width="390" height="306"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>
