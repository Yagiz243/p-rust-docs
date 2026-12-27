---
title: "text"
slug: components/text
description: "Text: P-Rust `text`"
---

Shows a text or a number.

```rust
text("Kinshasa").style(Style::Title),
text("The capital sits on the south bank of the river."),
text("Updated this morning").style(Style::Caption),
text("No connection").style(Style::Error),
text("Awa").style(Style::Heading).verified(true),
```

<figure class="demo flat" data-app="components" data-page="text"><img src="../../img/components/text.webp" alt="Text" width="390" height="224"><figcaption>The code above, running.</figcaption></figure>

| Option | What it does |
|---|---|
| `.style(Style::Title)` | the size: `Display`, `Title`, `Heading`, `Body`, `Caption` or `Error` |
| `.center()` | centres the text |
| `.one_line()` | cuts the text after one line, `.max_lines(n)` after several |
| `.accent()` | uses the accent colour, `.tint(color)` any colour |
| `.icon(Icon::Place)` | puts an icon before the text |
| `.verified(true)` | adds a badge, `.badges([..])` several coloured ones |
| `.on_click(msg)` | sends a message on tap |
