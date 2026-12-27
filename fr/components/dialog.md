---
title: ".dialog"
slug: components/dialog
description: "Une question: P-Rust `dialog`"
---

Pose une question par-dessus la page. Ajoute-la seulement quand l'état dit que tu poses la question. Le retour compte comme la deuxième réponse.

```rust
let page = screen("Task", [button("Delete").on_click(Msg::Ask(true))]);
if self.asking {
    page.dialog(dialog("Delete this task?", "You cannot undo this.", ("Delete", Msg::Ask(false)), ("Keep it", Msg::Ask(false))))
} else {
    page
}
```

<figure class="demo flat" data-app="components" data-page="dialog"><img src="../../img/components/dialog.webp" alt="Une question" width="390" height="520"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>
