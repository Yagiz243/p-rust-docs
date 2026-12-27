---
title: "bubble"
slug: components/bubble
description: "A chat message: P-Rust `bubble`"
---

The second argument says whether the message is from the user. Put `.stick_to_bottom()` on the screen, so that it follows new messages.

```rust
bubble("Where do we meet?", false).at(now() - 600),
bubble("In front of the hall.", true).at(now() - 300).status(3),
bubble("Perfect!", true).at(now()).status(1).quote("Awa", "Where do we meet?"),
```

<figure class="demo flat" data-app="components" data-page="bubble"><img src="../../img/components/bubble.webp" alt="A chat message" width="390" height="258"><figcaption>The code above, running.</figcaption></figure>

| Option | What it does |
|---|---|
| `.at(seconds)` | time of the message |
| `.status(3)` | ticks: 1 sent, 2 received, 3 read |
| `.quote("Awa", "text")` | shows the message it replies to |
| `.from(name, photo, first, last)` | says who wrote it, in a group |
| `.note("edited")` | writes a word before the time |
| `.on_long(msg)` | sends a message when pressed and held |
| `.with([..])` | adds a photo or a sound inside |
