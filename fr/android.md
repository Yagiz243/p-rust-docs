---
title: "Android et Play Store"
slug: android
description: "Fabrique l'APK d'une application en Rust avec P-Rust et prépare-la pour le Play Store."
---

## Fabriquer l'APK

```
p-rust build android
```

L'APK se trouve dans `target/p-rust/`. Il fonctionne à partir d'Android 8.

**Sans Android Studio** : crée un dépôt sur **ton** compte GitHub, qui peut rester privé, et envoies-y ton projet. Chaque
nouveau projet contient un fichier qui demande à GitHub de fabriquer l'APK. Il se télécharge dans l'onglet **Actions**.
Le dépôt de P-Rust sert seulement à télécharger le framework : ton code n'y va jamais.

Cet APK a une signature d'essai. Il s'installe à la main et se partage, mais il ne convient pas au Play Store.

Pour ajouter tes fichiers Android (une icône, par exemple), crée un dossier `android/` dans ton projet. Son contenu
remplace celui de P-Rust. L'exemple [`shop`](https://github.com/Yagiz243/p-rust-examples/tree/main/shop) le fait pour son icône.

## Publier sur le Play Store

1. Dans `Cargo.toml`, choisis ton vrai identifiant, par exemple `com.tonnom.tonapp`. Il est définitif.
2. Crée ta clé de signature, une seule fois. `keytool` est livré avec Java et Android Studio :

   ```
   keytool -genkeypair -v -keystore ma-cle.jks -alias ma-cle -keyalg RSA -keysize 4096 -validity 10000
   ```

   Garde ce fichier et son mot de passe en lieu sûr, avec une copie. Ne les mets jamais sur GitHub.
3. Donne la clé à P-Rust, puis fabrique le fichier :

   ```
   export P_RUST_KEY=ma-cle.jks
   export P_RUST_KEY_ALIAS=ma-cle
   export P_RUST_KEY_PASSWORD='ton mot de passe'
   p-rust build play
   ```

   Sous Windows, dans PowerShell, écris `$env:P_RUST_KEY = "ma-cle.jks"`, et de même pour les autres.
4. Crée un compte développeur sur [Google Play Console](https://play.google.com/console), qui est payant, et envoie le
   fichier `.aab` de `target/p-rust/`.

À chaque mise à jour, augmente `version` dans `Cargo.toml`.
