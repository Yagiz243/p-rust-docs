---
title: "stepper"
slug: components/stepper
description: "A quantity: P-Rust `stepper`"
---

Shows a number between a minus and a plus button. Without a message, a button is off.

```rust
stepper(self.quantity)
    .on_less(Msg::Quantity(self.quantity.saturating_sub(1)))
    .on_more(Msg::Quantity(self.quantity + 1)),
```

<figure class="demo flat" data-app="components" data-page="stepper"><img src="../../img/components/stepper.webp" alt="A quantity" width="390" height="72"><figcaption>The code above, running.</figcaption></figure>

| Option | What it does |
|---|---|
| `.on_less(msg)` | message of the minus button |
| `.on_more(msg)` | message of the plus button |
