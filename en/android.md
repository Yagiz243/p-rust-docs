---
title: "Android and Google Play"
slug: android
description: "Build the APK of a Rust app with P-Rust and prepare it for the Play Store."
---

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
   export P_RUST_KEY=my-key.jks
   export P_RUST_KEY_ALIAS=my-key
   export P_RUST_KEY_PASSWORD='your password'
   p-rust build play
   ```

   On Windows, in PowerShell, write `$env:P_RUST_KEY = "my-key.jks"`, and the same for the others.
4. Create a developer account on the [Google Play Console](https://play.google.com/console), which is not free, and upload
   the `.aab` file from `target/p-rust/`.

For each update, increase `version` in `Cargo.toml`.
