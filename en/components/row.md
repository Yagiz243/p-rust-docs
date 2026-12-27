---
title: "row, column"
slug: components/row
description: "Side by side: P-Rust `row`"
---

`row` puts components side by side, `column` one under the other. Together they build most layouts.

```rust
row([
    avatar("Ben"),
    column([text("Ben").style(Style::Heading), text("See you on Saturday!").style(Style::Caption)]),
    tag("2"),
]),
```

<figure class="demo flat" data-app="components" data-page="row"><img src="../../img/components/row.webp" alt="Side by side" width="390" height="92"><figcaption>The code above, running.</figcaption></figure>

| Option | What it does |
|---|---|
| `.top()` | aligns a row at the top |
