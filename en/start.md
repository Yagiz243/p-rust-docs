---
title: "Install and first app"
slug: start
description: "Install P-Rust and run your first Rust app on Android, iPhone, the web or a computer."
---

## Install

1. Install Rust from [rustup.rs](https://rustup.rs).
2. Install the tool:

   ```
   cargo install --git https://github.com/Yagiz243/p-rust p-rust-cli
   ```

That is all you need to try an app in the browser. To build an APK on your computer, also install
[Android Studio](https://developer.android.com/studio), then tick **NDK (Side by side)** in **SDK Manager > SDK Tools**.
`p-rust doctor` tells you what is missing.

## Create an app

```
p-rust new my-app
cd my-app
p-rust run web        # in the browser
p-rust run android    # on a connected phone or an emulator
p-rust run ios        # in the iPhone simulator, on a Mac
p-rust run windows    # in a window, on a PC
p-rust run mac        # in a window, on a Mac
p-rust run linux      # in a window, on Linux
```

To start from a finished app, add `--template` with one of these names:

| Name | App |
|---|---|
| `counter` | a counter |
| `todo` | a to-do list |
| `booking` | a booking form |
| `phone` | photos, notifications and location |
| `shop` | a shop |

```
p-rust new my-shop --template shop
```

The displayed name (`name`), the app identifier (`id`) and the icon colour (`color`) are set in `Cargo.toml`, under
`[package.metadata.p-rust]`. P-Rust writes a few words itself, such as "Back" and "Show", in English or French, following
the device. Add `language = "en"` to always have them in English.

## Understand the code

An app has three parts. Here is a complete counter:

```rust
use p_rust::*;

// 1. The state: what the app remembers.
#[derive(Default)]
struct Counter { total: i32 }

// 2. The messages: what can happen.
#[derive(Clone)]
enum Msg { Add }

impl App for Counter {
    type Msg = Msg;

    // A message arrives: change the state.
    fn update(&mut self, msg: Msg, _ctx: &mut Ctx<Msg>) {
        match msg {
            Msg::Add => self.total += 1,
        }
    }

    // 3. The screen, described from the state.
    fn view(&self) -> Widget<Msg> {
        screen("Counter", [
            text(self.total).style(Style::Display),
            button("Add").primary().on_click(Msg::Add),
        ])
    }
}

export_app!(Counter);
```

<figure class="demo" data-app="counter"><img src="../img/counter.webp" alt="The counter app" width="390" height="660"><figcaption>This is the app above, running in Rust.</figcaption></figure>

After each message, P-Rust calls `view` and updates the screen. To move between pages, keep the current page in the
state and pick the screen with `match`. Every component has its picture and its code in
[Components](components.html).
