---
title: ".sheet, .floating, .notice"
slug: components/sheet
description: "A panel, a floating button, a passing message: P-Rust `sheet`"
---

`.sheet` slides a panel up from the bottom. `.floating` puts a round button in the corner. `.notice` shows a short message: remove it with `ctx.after(2500, Msg::Clear)`.

```rust
let page = screen("Post", [text("A day of work.")]).floating(Icon::Add, "Create", Msg::Open(true));
let page = if self.saved { page.notice("Saved") } else { page };
if self.open {
    page.sheet([menu_item(Icon::Send, "Share", "").on_click(Msg::Save)], Msg::Open(false))
} else {
    page
}
```

<figure class="demo flat" data-app="components" data-page="sheet"><img src="../../img/components/sheet.webp" alt="A panel, a floating button, a passing message" width="390" height="520"><figcaption>The code above, running.</figcaption></figure>
