---
title: "row, column"
slug: components/row
description: "Côte à côte: P-Rust `row`"
---

`row` met les composants côte à côte, `column` les uns sous les autres. Ensemble, ils font la plupart des mises en page.

```rust
row([
    avatar("Ben"),
    column([text("Ben").style(Style::Heading), text("See you on Saturday!").style(Style::Caption)]),
    tag("2"),
]),
```

<figure class="demo flat" data-app="components" data-page="row"><img src="../../img/components/row.webp" alt="Côte à côte" width="390" height="92"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>

| Option | Ce que ça fait |
|---|---|
| `.top()` | aligne une ligne en haut |
