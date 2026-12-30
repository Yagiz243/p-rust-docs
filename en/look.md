---
title: "Colours and tabs"
slug: look
description: "Change the colours, shapes and tabs of a Rust app built with P-Rust."
---

## Choose the look

Two functions of `impl App` change the whole app. `theme` sets the colours, `look` sets the shapes:

```rust
fn theme(&self) -> Theme {
    Theme {
        light: Palette { background: Color(0xf4f6f3), surface: Color(0xffffff), text: Color(0x18231f), accent: Color(0x2f5d50), on_accent: Color(0xffffff) },
        dark: Palette { background: Color(0x101614), surface: Color(0x19211e), text: Color(0xf1f5f2), accent: Color(0x8fd0b8), on_accent: Color(0x10211b) },
        radius: 20,
        font: Font::Sans,
    }
}

fn look(&self) -> Look {
    Look { pill: true, glass: true, outline: true, compact: true, ..Default::default() }
}
```

| `Look` field | Effect |
|---|---|
| `pill` | pill-shaped buttons |
| `glass` | a bottom menu that floats above the page |
| `outline` | thin borders instead of shadows |
| `compact` | smaller text and spacing |
| `system_font` | the phone's own font instead of Figtree |
| `dark` | `Some(true)` forces dark, `Some(false)` forces light, `None` follows the phone |
| `button` | colours of the main buttons: `Some((background, text))` |

## Tabs you can swipe

`chips` becomes a row of tabs with `lines`. Add `swipe`, and a left or right swipe on the page moves to the next tab, on
the web, Android and iPhone:

```rust
screen("Home", [
    chips([
        chip("Feed", self.tab == 0, Msg::Tab(0)),
        chip("Videos", self.tab == 1, Msg::Tab(1)),
    ]).lines().swipe(),
    // the content of the selected tab
])
```

A swipe sends the message of the next tab, as if it had been tapped. When the finger lands on a scrolling row, a set of
photos or a map, that element moves and the page stays still. Use `swipe` on one row per screen only.
