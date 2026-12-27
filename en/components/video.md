---
title: "video"
slug: components/video
description: "A video: P-Rust `video`"
---

Takes the address of a video, or the `id` of a video picked with `ctx.pick_video`.

```rust
video(format!("{PHOTOS}/one.mp4")).ratio(4.0, 3.0).quiet(),
```

<figure class="demo flat" data-app="components" data-page="video"><img src="../../img/components/video.webp" alt="A video" width="390" height="290"><figcaption>The code above, running.</figcaption></figure>

| Option | What it does |
|---|---|
| `.quiet()` | starts by itself, without sound |
| `.ratio(4.0, 3.0)` | shape of the video |
| `.on_click(msg)` | sends a message on tap |
