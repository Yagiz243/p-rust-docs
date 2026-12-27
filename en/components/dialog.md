---
title: ".dialog"
slug: components/dialog
description: "A question: P-Rust `dialog`"
---

Shows a question over the page. Add it only while the state says you are asking. Going back counts as the second answer.

```rust
let page = screen("Task", [button("Delete").on_click(Msg::Ask(true))]);
if self.asking {
    page.dialog(dialog("Delete this task?", "You cannot undo this.", ("Delete", Msg::Ask(false)), ("Keep it", Msg::Ask(false))))
} else {
    page
}
```

<figure class="demo flat" data-app="components" data-page="dialog"><img src="../../img/components/dialog.webp" alt="A question" width="390" height="520"><figcaption>The code above, running.</figcaption></figure>
