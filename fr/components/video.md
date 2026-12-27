---
title: "video"
slug: components/video
description: "Une vidéo: P-Rust `video`"
---

Prend l'adresse d'une vidéo, ou l'`id` d'une vidéo choisie avec `ctx.pick_video`.

```rust
video(format!("{PHOTOS}/one.mp4")).ratio(4.0, 3.0).quiet(),
```

<figure class="demo flat" data-app="components" data-page="video"><img src="../../img/components/video.webp" alt="Une vidéo" width="390" height="290"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>

| Option | Ce que ça fait |
|---|---|
| `.quiet()` | se lance toute seule, sans le son |
| `.ratio(4.0, 3.0)` | forme de la vidéo |
| `.on_click(msg)` | envoie un message quand on la touche |
