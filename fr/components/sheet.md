---
title: ".sheet, .floating, .notice"
slug: components/sheet
description: "Un panneau, un bouton flottant, un petit message: P-Rust `sheet`"
---

`.sheet` fait monter un panneau du bas. `.floating` met un bouton rond dans le coin. `.notice` montre un petit message : retire-le avec `ctx.after(2500, Msg::Clear)`.

```rust
let page = screen("Post", [text("A day of work.")]).floating(Icon::Add, "Create", Msg::Open(true));
let page = if self.saved { page.notice("Saved") } else { page };
if self.open {
    page.sheet([menu_item(Icon::Send, "Share", "").on_click(Msg::Save)], Msg::Open(false))
} else {
    page
}
```

<figure class="demo flat" data-app="components" data-page="sheet"><img src="../../img/components/sheet.webp" alt="Un panneau, un bouton flottant, un petit message" width="390" height="520"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>
