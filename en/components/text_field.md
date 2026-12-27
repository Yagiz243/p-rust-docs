---
title: "text_field"
slug: components/text_field
description: "A text field: P-Rust `text_field`"
---

Keep the text in the state, and give it back in the second argument. `on_input` sends the whole text at each letter: `Msg::Name(String)` gives `.on_input(Msg::Name)`.

```rust
text_field("Name", &self.name).placeholder("Awa").on_input(Msg::Name).on_submit(Msg::Save),
text_field("Password", "").password().on_input(Msg::Name),
text_field("Message", "").multiline().on_input(Msg::Name),
```

<figure class="demo flat" data-app="components" data-page="text_field"><img src="../../img/components/text_field.webp" alt="A text field" width="390" height="374"><figcaption>The code above, running.</figcaption></figure>

| Option | What it does |
|---|---|
| `.on_submit(msg)` | sends a message with the Enter key |
| `.placeholder("Awa")` | shows an example while the field is empty |
| `.password()` | hides the text and adds a Show button |
| `.multiline()` | allows several lines |
| `.icon(Icon::Search)` | puts an icon at the start |
