# P-Rust guide

1. [Install](#install)
2. [Create an app](#create-an-app)
3. [Understand the code](#understand-the-code)
4. [Choose the look](#choose-the-look)
5. [Tabs you can swipe](#tabs-you-can-swipe)
6. [Build a social feed](#build-a-social-feed)
7. [Keep data](#keep-data)
8. [Talk to a server](#talk-to-a-server)
9. [Use the phone](#use-the-phone)
10. [Write the backend](#write-the-backend)
11. [Build the APK](#build-the-apk)
12. [Publish on Google Play](#publish-on-google-play)
13. [Build for iPhone](#build-for-iphone)
14. [Build for Windows](#build-for-windows)
15. [Build for Mac](#build-for-mac)
16. [Build for Linux](#build-for-linux)
17. [New to Rust?](#new-to-rust)

> The command line tool still prints its messages in French, and some option names are French words. An English version is being written. This guide explains each of them.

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

To start from a finished app, add `--modele` (template) with one of these names:

| Name | App |
|---|---|
| `compteur` | a counter |
| `taches` | a to-do list |
| `formulaire` | a booking form |
| `telephone` | photos, notifications and location |
| `boutique` | a shop |

```
p-rust new my-shop --modele boutique
```

The displayed name (`nom`), the app identifier (`id`) and the icon colour (`couleur`) are set in `Cargo.toml`, under
`[package.metadata.p-rust]`.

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

After each message, P-Rust calls `view` and updates the screen. To move between pages, keep the current page in the
state and pick the screen with `match`. Every component is listed in
[AGENTS.md](https://github.com/Yagiz243/p-rust/blob/main/cli/modeles/depart/AGENTS.md#composants) (in French for now).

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

## Build a social feed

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

## Keep data

Add two functions to `impl App`. P-Rust stores this text on the device and gives it back at startup:

```rust
fn save(&self) -> Option<String> {
    serde_json::to_string(&self.data).ok()
}

fn load(&mut self, saved: &str) {
    if let Ok(data) = serde_json::from_str(saved) {
        self.data = data;
    }
}
```

P-Rust does not encrypt this data. Never put a password in it.

## Talk to a server

```rust
use p_rust::http::{Error, Request};

// In update:
Msg::Load => {
    ctx.send(Request::get("https://example.com/notes"), |response| Msg::Notes(response.json()));
}
Msg::Notes(Ok(notes)) => self.notes = notes,
Msg::Notes(Err(Error::Unreachable)) => self.error = Some("No connection.".into()),
Msg::Notes(Err(_)) => self.error = Some("The server had a problem.".into()),
```

`send` does not wait: the app stays responsive, and the answer comes back later as a message. There are also `post`,
`put` and `delete`, with `.json(&value)` to send data and `.bearer(&token)` to prove who is signed in.

### In real time

A normal request asks a question and waits for the answer. To let the server speak whenever it wants, as in a chat, keep
a connection open:

```rust
use p_rust::live::Event;

fn start(&mut self, ctx: &mut Ctx<Msg>) {
    ctx.connect("live", "wss://example.com/live", Msg::Live);
}

// In update:
Msg::Live(Event::Open) => ctx.emit("live", &hello),
Msg::Live(Event::Message(text)) => { /* a message from the server */ }
Msg::Live(Event::Closed) => ctx.after(3000, Msg::Reconnect),
```

The connection stops when the app is closed, and the phone may cut it in the background: when the app comes back,
reconnect and reload what has changed. The
[`chat`](https://github.com/Yagiz243/p-rust-examples/tree/main/chat) example shows all this, with its server. To try it,
from the `p-rust-examples` folder:

```
cargo run -p discussion-serveur
```

then, in another terminal, `cd chat/app` and `p-rust run web`. Open the page in two different browsers to talk between
two people.

## Use the phone

In `update`, `ctx` gives access to the phone:

```rust
Msg::Take => ctx.take_photo(Msg::Photo),
Msg::Photo(Ok(photo)) => self.photo = Some(photo),
Msg::Photo(Err(e)) => self.error = Some(format!("{e:?}")),
Msg::Remind => ctx.notify(
    Notification::new(1, "Reminder", "It's time!").after_seconds(3600),
    Msg::Reminded,
),
```

| You want | Code |
|---|---|
| Take or pick a photo | `ctx.take_photo(Msg::Photo)`, `ctx.pick_photo(Msg::Photo)` |
| Show a photo | `photo(&p).height(200)` in `view` |
| Send a photo to the server | `Request::post(url).photo(&p)` |
| Record a voice message | `ctx.record(Msg::Started)`, then `ctx.stop_recording(Msg::Voice)` or `ctx.cancel_recording()` |
| Pick a video | `ctx.pick_video(Msg::Video)` |
| Pick a document | `ctx.pick_file(Msg::Document)`: its name is in `media.name` |
| Send a voice message, a video or a document | `Request::post(url).media(&m)` |
| Send the file inside a form | `Request::post(url).media(&m).form("file")` |
| Show a sound, a video or a photo from the Internet | `audio(url, seconds)`, `video(url)`, `photo_at(url)` in `view` |
| Show a map | `map(latitude, longitude)` in `view` |
| Notification, now or later | `ctx.notify(notification, Msg::Done)` |
| Location | `ctx.locate(Msg::Position)` |
| Call, SMS, email | `ctx.call(number)`, `ctx.sms(number, text)`, `ctx.email(address, subject, text)` |
| Share, copy, open a website | `ctx.share(text)`, `ctx.copy(text)`, `ctx.open(url)` |
| Vibrate | `ctx.vibrate()` |

Notifications, location (`position`) and the microphone (`micro`) need the user's permission. Declare them in
`Cargo.toml`:

```toml
[package.metadata.p-rust]
permissions = ["notifications", "position", "micro"]
```

The user can refuse: always handle the `Err` case. Photos need no permission.

Good to know:

- Calls and SMS are only prepared: the user presses the button to call or send.
- On Android, a scheduled notification is lost if the phone restarts.
- Notifications sent by a server work on the web, with `ctx.subscribe_push`: see the `chat` example. They are not
  available yet in the Android, iPhone and desktop apps.
- Some features are limited in the browser. On iPhone, web notifications require adding the page to the Home Screen.

`p-rust new demo --modele telephone` creates an app that shows all these features.

## Write the backend

The backend is a separate program that runs on a server. It can be written in Rust, Node.js, PHP or anything else: it
only has to receive and return JSON.

[`notes`](https://github.com/Yagiz243/p-rust-examples/tree/main/notes) is a complete example, with accounts and notes.
Start the server in one terminal:

```
cargo run -p carnet-serveur
```

and the app in another:

```
cd notes/app
p-rust run web
```

This is what the server can do. The same contract can be written in any language. Its paths and fields are in French:
`nom` is the name, `mot_de_passe` the password, `jeton` the token, `texte` the text.

| Request | Sends | Receives |
|---|---|---|
| `POST /inscription` (sign up) | `{"nom", "mot_de_passe"}` | `{"nom", "jeton"}` |
| `POST /connexion` (sign in) | `{"nom", "mot_de_passe"}` | `{"nom", "jeton"}` |
| `POST /deconnexion` (sign out) | the token | nothing |
| `GET /notes` | the token | `[{"id", "texte"}]` |
| `POST /notes` | the token, `{"texte"}` | `{"id", "texte"}` |
| `DELETE /notes/{id}` | the token | nothing |

With Rust on both sides, the app and the server share their types (`notes/types`): change a field, and the compiler
shows everything that must be updated.

**Before you put a server online:**

- use HTTPS: P-Rust Android apps refuse HTTP, except to your own computer during development
- store passwords hashed, as in the example, never in plain text
- limit the number of sign-in attempts: the example does not
- check on the server who owns each piece of data
- never put a secret key in the app, because anyone can read it in the APK
- back up the database

## Build the APK

```
p-rust build android
```

The APK is in `target/p-rust/`. It works on Android 8 and later.

**Without Android Studio**: create a repository on **your** GitHub account, private if you like, and push your project
to it. Every new project contains a file that asks GitHub to build the APK. Download it from the **Actions** tab. Your
code never goes to the P-Rust repository, which is only used to download the framework.

This APK has a test signature. You can install it by hand and share it, but Google Play does not accept it.

To add your own Android files, such as an icon, create an `android/` folder in your project. Its content replaces the
files of P-Rust. The [`shop`](https://github.com/Yagiz243/p-rust-examples/tree/main/shop) example does this for its icon.

## Publish on Google Play

1. In `Cargo.toml`, choose your real identifier, such as `com.yourname.yourapp`. It is permanent.
2. Create your signing key, only once. `keytool` comes with Java and Android Studio:

   ```
   keytool -genkeypair -v -keystore my-key.jks -alias my-key -keyalg RSA -keysize 4096 -validity 10000
   ```

   Keep this file and its password in a safe place, with a copy. Never put them on GitHub.
3. Give the key to P-Rust, then build the file:

   ```
   export P_RUST_CLE=my-key.jks
   export P_RUST_CLE_ALIAS=my-key
   export P_RUST_CLE_MOT_DE_PASSE='your password'
   p-rust build play
   ```

   On Windows, in PowerShell, write `$env:P_RUST_CLE = "my-key.jks"`, and the same for the others.
4. Create a developer account on the [Google Play Console](https://play.google.com/console), which is not free, and upload
   the `.aab` file from `target/p-rust/`.

For each update, increase `version` in `Cargo.toml`.

## Build for iPhone

The same Rust code runs on iPhone, from iOS 17. Apple requires a Mac with Xcode to compile it.

```
p-rust run ios      # try it in the simulator
p-rust build ios    # prepare the Xcode project
```

To install on a real iPhone or publish, open the project made by `p-rust build ios`, then choose your team in
**Signing & Capabilities**. A free Apple account is enough to try the app on your own iPhone for a few days. The App
Store and TestFlight require the paid developer program.

**Without a Mac**, GitHub can check that the app compiles. Add `.github/workflows/ios.yml`:

```yaml
name: iOS
on: [push, workflow_dispatch]
jobs:
  ios:
    runs-on: macos-15
    steps:
      - uses: actions/checkout@v4
      - run: cargo install --git https://github.com/Yagiz243/p-rust p-rust-cli
      - run: p-rust run ios
      - run: sleep 5 && xcrun simctl io booted screenshot capture.png
      - uses: actions/upload-artifact@v4
        with: { name: capture, path: capture.png }
```

This gives you a screenshot, not an app to install, which needs Apple's signature. In a private repository, these
machines use up GitHub's free minutes quickly.

## Build for Windows

You need a PC with Windows 10 or 11, Rust, and the
[Build Tools for Visual Studio](https://visualstudio.microsoft.com/visual-cpp-build-tools/) (tick
"Desktop development with C++"). `p-rust doctor` tells you if something is missing. Then:

```
p-rust build windows
```

You get a single `.exe` file of a few megabytes, ready to share.

- The app's Rust code runs directly on Windows: it can read files and use any Rust library. Put that code behind
  `#[cfg(windows)]` if the app also exists on phones.
- On a large screen, the menu moves to the side and grids use more columns.
- Data stays in `%LOCALAPPDATA%`, in a folder named after the `id`.
- The screen is drawn by WebView2, already present on Windows 11 and almost every Windows 10.
- Without a paid signature, Windows shows a warning at first launch: "More info", then "Run anyway".

Without a PC, GitHub can build the `.exe`: copy
[this file](https://github.com/Yagiz243/p-rust-examples/blob/main/.github/workflows/windows.yml) and keep the first steps.

## Build for Mac

You need a Mac with Rust and Apple's tools, installed with `xcode-select --install`. The full Xcode is not needed. Then:

```
p-rust run mac      # open it in a window
p-rust build mac    # build the .app and a .zip to share, in target/p-rust/
```

- The same app runs on Apple silicon (M1 and later) and Intel Macs, from macOS 11.
- It has its icon and a menu: copy, paste, full screen, quit. The menu is in French for now.
- Data stays in `~/Library/Application Support`, in a folder named after the `id`.
- Location and notifications are not available on Mac yet.
- Without a paid Apple account, macOS blocks the first launch of a downloaded app. The user goes to
  **System Settings > Privacy & Security**, then clicks **Open Anyway**. P-Rust does not yet handle Apple's signature and
  notarization, which avoid this step.

**Without a Mac**, GitHub can build it. Add `.github/workflows/mac.yml`:

```yaml
name: Mac
on: workflow_dispatch
jobs:
  mac:
    runs-on: macos-15
    steps:
      - uses: actions/checkout@v4
      - run: cargo install --git https://github.com/Yagiz243/p-rust p-rust-cli
      - run: p-rust build mac
      - uses: actions/upload-artifact@v4
        with: { name: mac, path: target/p-rust/*-mac.zip }
```

Start it from the **Actions** tab, then download the result there. In a private repository, these machines use up
GitHub's free minutes quickly.

## Build for Linux

The same Rust code, in a real window. On Ubuntu or Debian, first install what draws the screen:

```
sudo apt install build-essential pkg-config libssl-dev libgtk-3-dev libwebkit2gtk-4.1-dev
```

Then, in your app's folder:

```
p-rust run linux      # open it in a window
p-rust build linux    # build the program, in target/p-rust/
```

- You get a single file of a few megabytes. The person who receives it needs `libwebkit2gtk-4.1-0`, already present on
  many desktops: `sudo apt install libwebkit2gtk-4.1-0`.
- On a large screen, the menu moves to the side and grids use more columns.
- Build on the oldest Linux version you want to support: the program will also run on newer ones.
- Data stays in `~/.local/share`, in a folder named after the `id`.
- There is no `.deb` package yet, and no icon is added to the menu.

`p-rust build desktop` builds for the computer you are on: Windows, Mac or Linux.

## New to Rust?

A P-Rust app is written in Rust, and there is no way around it yet. But you need little of it to start.

**1. Start from a template.** Create an app with `--modele boutique`, then change the texts, prices and colours in
`src/lib.rs`. Run `p-rust run web` again after each change.

**2. Get help from an AI.** Every new project contains `AGENTS.md`, a summary of P-Rust made for assistants. Give it this
file and your `src/lib.rs`, then ask, for example: "Add a Contacts page to the bottom bar." Read the result, then run
`cargo test` and `p-rust run web`.

**3. Learn what you need.** For a P-Rust app, this is enough at first:

- text and numbers: `String`, `i32`, `bool`
- groups of data: `struct` and `Vec`
- choices: `enum`, `match` and `if`
- missing values: `Option`

The hard parts of Rust, such as lifetimes and threads, are almost never needed here. In
[the Rust book](https://doc.rust-lang.org/book/), chapters 1 to 6 and 8 cover this list.
