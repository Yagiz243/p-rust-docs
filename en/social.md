---
title: "A social feed"
slug: social
description: "Build a social feed in Rust with P-Rust, with the code for each part."
---

| You want | Code |
|---|---|
| A flat post, without a card | `card([..]).flat()`, then `divider()` |
| A photo that reacts to one and two taps | `photo_at(url).ratio(4.0, 5.0).on_click(msg).on_double(msg)` |
| Several photos, with "1/3" | `strip(0, [..]).paged()` |
| A video that starts without sound | `video(url).ratio(4.0, 5.0).quiet()` |
| A heart and its count | `icon_button(icon, "Like").plain().small().count("12").active(liked)` |
| Story circles | `strip(74, [photo_at(url).size(60).round().ring(true), ..])` |
| A full-screen story | `screen("Story", [story(StoryPage { .. })])` |
| Full-screen videos | `reels([reel(url).with([..]).action(icon, "More", false, msg)])` |
| A tight gallery | `grid([..]).columns(3).tight()` |
| Coloured badges after a name | `text(name).badges([Color(0x1d8fe0)])` |
| A profile page | `banner(Some(cover), Some(photo), name)` |
| A calendar | `calendar("January 2027", 4, days).arrows(None, Some(msg))` |
| A curve | `curve([3.0, 5.0, 9.0], "1 Dec", "31 Dec")` |
| A map with several points | `pin_map([pin(latitude, longitude, name, selected, msg)])` |
| Loading more items | `loading().on_seen(Msg::More)`, last in the list |
| Pull to refresh | `my_screen.on_refresh(msg)` |
| A floating round button | `my_screen.floating(Icon::Add, "Create", msg)` |
| A panel that slides up | `my_screen.sheet([..], Msg::Close)` |
| A short passing message | `my_screen.notice("Saved")`, then `ctx.after(2500, Msg::Clear)` |

In a conversation, a `bubble` can reply to another one, show its author and open a menu:

```rust
bubble("I'll bring the flowers.", true)
    .at(time)
    .status(3)                               // 1 sent, 2 received, 3 read
    .quote("Awa", "In front of the hall, at 2 pm.")
    .note("edited")
    .on_long(Msg::Menu)                      // press and hold
```

In a group, `.from(name, photo, first, last)` shows the name on the first message of a series and the photo beside the
last one.

The [`showcase`](https://github.com/Yagiz243/p-rust-examples/tree/main/showcase) example brings all of this together:

```
git clone https://github.com/Yagiz243/p-rust-examples
cd p-rust-examples/showcase
p-rust run web
```
