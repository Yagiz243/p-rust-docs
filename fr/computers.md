---
title: "Windows, Mac et Linux"
slug: computers
description: "Fabrique une application de bureau en Rust pour Windows, Mac et Linux avec P-Rust."
---

## Faire la version Windows

Il faut un PC sous Windows 10 ou 11, avec Rust et les
[Build Tools pour Visual Studio](https://visualstudio.microsoft.com/fr/visual-cpp-build-tools/) (coche
« Développement Desktop en C++ »). `p-rust doctor` dit s'il manque quelque chose. Puis :

```
p-rust build windows
```

Tu obtiens un seul fichier `.exe`, de quelques mégaoctets, à partager tel quel.

- Le code Rust de l'application tourne directement dans Windows : elle peut lire des fichiers et utiliser toutes les
  bibliothèques Rust. Entoure ce code de `#[cfg(windows)]` si l'application existe aussi sur téléphone.
- Sur grand écran, le menu passe sur le côté et les grilles prennent plus de colonnes.
- Les données restent dans `%LOCALAPPDATA%`, dans un dossier au nom de l'`id`.
- L'écran est dessiné par WebView2, déjà présent dans Windows 11 et dans presque tous les Windows 10.
- Sans signature payante, Windows affiche un avertissement au premier lancement : « Informations complémentaires »,
  puis « Exécuter quand même ».

Sans PC, GitHub peut fabriquer le `.exe` : copie [ce fichier](https://github.com/Yagiz243/p-rust-examples/blob/main/.github/workflows/windows.yml) et garde les premières étapes.

## Faire la version Mac

Il faut un Mac avec Rust et les outils d'Apple, qui s'installent avec `xcode-select --install`. Xcode en entier n'est pas
nécessaire. Puis :

```
p-rust run mac      # l'ouvre dans une fenêtre
p-rust build mac    # fabrique le .app et un .zip à partager, dans target/p-rust/
```

- La même application marche sur les Mac Apple (M1 et suivants) et sur les Mac Intel, à partir de macOS 11.
- Elle a son icône, et un menu en français : copier, coller, plein écran, quitter.
- Les données restent dans `~/Library/Application Support`, dans un dossier au nom de l'`id`.
- La position et les notifications ne sont pas encore disponibles sur Mac.
- Sans compte Apple payant, macOS bloque le premier lancement d'une application téléchargée. La personne va dans
  **Réglages Système > Confidentialité et sécurité**, puis touche **Ouvrir quand même**. La signature et la
  vérification par Apple, qui évitent cette étape, ne sont pas encore faites par P-Rust.

**Sans Mac**, GitHub peut la fabriquer. Ajoute `.github/workflows/mac.yml` :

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

Lance-le dans l'onglet **Actions**, puis télécharge le résultat au même endroit. Dans un dépôt privé, ces machines
consomment vite les minutes gratuites de GitHub.

## Faire la version Linux

Le même code Rust, dans une vraie fenêtre. Sur Ubuntu ou Debian, installe d'abord ce qui dessine l'écran :

```
sudo apt install build-essential pkg-config libssl-dev libgtk-3-dev libwebkit2gtk-4.1-dev
```

Puis, dans le dossier de ton application :

```
p-rust run linux      # l'ouvre dans une fenêtre
p-rust build linux    # fabrique le programme, dans target/p-rust/
```

- Tu obtiens un seul fichier, de quelques mégaoctets. Chez la personne qui le reçoit, il faut `libwebkit2gtk-4.1-0`,
  déjà présent sur beaucoup de bureaux : `sudo apt install libwebkit2gtk-4.1-0`.
- Sur grand écran, le menu passe sur le côté et les grilles prennent plus de colonnes.
- Fabrique-le sur la version de Linux la plus ancienne que tu veux servir : il marchera aussi sur les plus récentes.
- Les données restent dans `~/.local/share`, dans un dossier au nom de l'`id`.
- Il n'y a pas encore de paquet `.deb`, ni d'icône ajoutée au menu.

`p-rust build desktop` fabrique pour l'ordinateur où tu es : Windows, Mac ou Linux.
