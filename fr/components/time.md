---
title: "time"
slug: components/time
description: "Une date ou une heure: P-Rust `time`"
---

Prend des secondes depuis 1970 et les écrit dans le fuseau du téléphone. `now()` donne l'heure qu'il est.

```rust
time(now() - 60),
time(now() - 3 * 86400),
```

<figure class="demo flat" data-app="components" data-page="time"><img src="../../img/components/time.webp" alt="Une date ou une heure" width="390" height="83"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>
