---
title: "avatar"
slug: components/avatar
description: "A person's initials: P-Rust `avatar`"
---

Shows a circle with the initials of a name. For a photo, use `photo_at(url).round()`.

```rust
row([avatar("Awa Mbala"), text("Awa Mbala").style(Style::Heading)]),
```

<figure class="demo flat" data-app="components" data-page="avatar"><img src="../../img/components/avatar.webp" alt="A person's initials" width="390" height="92"><figcaption>The code above, running.</figcaption></figure>
