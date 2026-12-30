---
title: "Windows, Mac and Linux"
slug: computers
description: "Build a desktop app in Rust for Windows, Mac and Linux with P-Rust."
---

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
- It has its icon and a menu: copy, paste, full screen, quit.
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
