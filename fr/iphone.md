---
title: "iPhone"
slug: iphone
description: "Fabrique et lance une application en Rust sur iPhone avec P-Rust."
---

Le même code Rust fonctionne sur iPhone, à partir d'iOS 17. Apple demande un Mac avec Xcode pour le compiler.

```
p-rust run ios      # essaie dans le simulateur
p-rust build ios    # prépare le projet Xcode
```

Pour installer sur un vrai iPhone ou publier, ouvre le projet créé par `p-rust build ios`, puis choisis ton équipe dans
**Signing & Capabilities**. Un compte Apple gratuit suffit pour essayer sur ton propre iPhone, pendant quelques jours.
L'App Store et TestFlight demandent le programme développeur payant.

**Sans Mac**, GitHub peut vérifier que l'application compile. Ajoute `.github/workflows/ios.yml` :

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

Cela donne une capture d'écran, pas une application à installer : pour cela, il faut la signature d'Apple.
Dans un dépôt privé, ces machines consomment vite les minutes gratuites de GitHub.
