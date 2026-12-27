---
title: "stepper"
slug: components/stepper
description: "Une quantité: P-Rust `stepper`"
---

Montre un nombre entre un bouton moins et un bouton plus. Sans message, un bouton est éteint.

```rust
stepper(self.quantity)
    .on_less(Msg::Quantity(self.quantity.saturating_sub(1)))
    .on_more(Msg::Quantity(self.quantity + 1)),
```

<figure class="demo flat" data-app="components" data-page="stepper"><img src="../../img/components/stepper.webp" alt="Une quantité" width="390" height="72"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>

| Option | Ce que ça fait |
|---|---|
| `.on_less(msg)` | message du bouton moins |
| `.on_more(msg)` | message du bouton plus |
