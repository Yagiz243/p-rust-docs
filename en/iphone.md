---
title: "iPhone"
slug: iphone
description: "Build and run a Rust app on iPhone with P-Rust."
---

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
