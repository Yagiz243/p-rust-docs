---
title: "banner"
slug: components/banner
description: "The top of a profile: P-Rust `banner`"
---

Shows a wide cover with a round photo over it. Without a photo, it shows the first letter of the name.

```rust
banner(Some(&photo(4)), Some(&photo(1)), "Awa Decor"),
text("Awa Decor").style(Style::Title).verified(true),
```

<figure class="demo flat" data-app="components" data-page="banner"><img src="../../img/components/banner.webp" alt="The top of a profile" width="390" height="306"><figcaption>The code above, running.</figcaption></figure>
