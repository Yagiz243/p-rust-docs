---
title: "reveal"
slug: components/reveal
description: "Content that opens and closes: P-Rust `reveal`"
---

Keep it in the view even when closed: that is what makes the animation possible.

```rust
switch("Round trip", self.open).on_toggle(Msg::Open(!self.open)),
reveal(self.open, [date_field("Return day", &self.day).on_input(Msg::Day)]),
```

<figure class="demo flat" data-app="components" data-page="reveal"><img src="../../img/components/reveal.webp" alt="Content that opens and closes" width="390" height="186"><figcaption>The code above, running.</figcaption></figure>
