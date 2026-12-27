---
title: "photo_at, photo"
slug: components/photo_at
description: "A photo from the Internet: P-Rust `photo_at`"
---

Shows the photo at an address. For a photo taken with `ctx.take_photo`, use `photo(&p)`: it has the same options.

```rust
photo_at(photo(3)).ratio(4.0, 3.0).overlay("Wedding", "12 photos").favorite(self.liked, Msg::Like),
row([
    photo_at(photo(1)).size(64).round().ring(true),
    photo_at("").size(64).round().fallback("Awa"),
]),
```

<figure class="demo flat" data-app="components" data-page="photo_at"><img src="../../img/components/photo_at.webp" alt="A photo from the Internet" width="390" height="370"><figcaption>The code above, running.</figcaption></figure>

| Option | What it does |
|---|---|
| `.ratio(4.0, 3.0)` | shape of the photo, or `.height(200)`, or `.size(64)` |
| `.round()` | cuts it as a circle, `.ring(true)` adds a coloured ring |
| `.fallback("Awa")` | shows the first letter of a name when the photo is missing |
| `.overlay("Title", "detail")` | writes at the bottom of the photo |
| `.favorite(yes, msg)` | puts a heart on it |
| `.on_click(msg)` | sends a message on tap, `.on_double(msg)` on two taps |
