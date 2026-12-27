---
title: "card"
slug: components/card
description: "A block on its own background: P-Rust `card`"
---

Groups what belongs together. With `on_click`, the whole card can be tapped.

```rust
card([text("Mango").style(Style::Heading), text("1,500 FC each")]).on_click(Msg::Save),
card([text("Fresh fruit").style(Style::Title), text("Until Sunday.")]).primary(),
card([text("Selected")]).chosen(),
```

<figure class="demo flat" data-app="components" data-page="card"><img src="../../img/components/card.webp" alt="A block on its own background" width="390" height="291"><figcaption>The code above, running.</figcaption></figure>

| Option | What it does |
|---|---|
| `.primary()` | highlights the card |
| `.chosen()` | shows it as the selected one |
| `.flat()` | removes the background and the frame |
| `.flush()` | lets photos and videos touch the edges |
