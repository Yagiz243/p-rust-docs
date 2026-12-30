---
title: "Utiliser le téléphone"
slug: phone
description: "Utilise les fonctions du téléphone depuis une application en Rust avec P-Rust."
---

Dans `update`, `ctx` donne accès au téléphone :

```rust
Msg::Prendre => ctx.take_photo(Msg::Photo),
Msg::Photo(Ok(photo)) => self.photo = Some(photo),
Msg::Photo(Err(e)) => self.erreur = Some(format!("{e:?}")),
Msg::Rappeler => ctx.notify(
    Notification::new(1, "Rappel", "C'est l'heure !").after_seconds(3600),
    Msg::RappelPrevu,
),
```

| Besoin | Code |
|---|---|
| Prendre ou choisir une photo | `ctx.take_photo(Msg::Photo)`, `ctx.pick_photo(Msg::Photo)` |
| Afficher une photo | `photo(&p).height(200)` dans `view` |
| Envoyer une photo au serveur | `Request::post(url).photo(&p)` |
| Enregistrer un vocal | `ctx.record(Msg::Debut)`, puis `ctx.stop_recording(Msg::Vocal)` ou `ctx.cancel_recording()` |
| Choisir une vidéo | `ctx.pick_video(Msg::Video)` |
| Choisir un document | `ctx.pick_file(Msg::Document)` : son nom est dans `media.name` |
| Envoyer un vocal, une vidéo ou un document | `Request::post(url).media(&m)` |
| Afficher un son, une vidéo, une photo en ligne | `audio(url, secondes)`, `video(url)`, `photo_at(url)` dans `view` |
| Envoyer le fichier dans un formulaire | `Request::post(url).media(&m).form("file")` |
| Afficher une carte | `map(latitude, longitude)` dans `view` |
| Notification, maintenant ou plus tard | `ctx.notify(notification, Msg::Fait)` |
| Position | `ctx.locate(Msg::Position)` |
| Appel, SMS, e-mail | `ctx.call(numero)`, `ctx.sms(numero, texte)`, `ctx.email(adresse, sujet, texte)` |
| Partager, copier, ouvrir un site | `ctx.share(texte)`, `ctx.copy(texte)`, `ctx.open(url)` |
| Vibrer | `ctx.vibrate()` |

Les notifications, la position et le micro demandent l'accord de l'utilisateur. Déclare-les dans `Cargo.toml` :

```toml
[package.metadata.p-rust]
permissions = ["notifications", "location", "microphone"]
```

L'utilisateur peut refuser : traite toujours le cas `Err`. Les photos n'ont pas besoin d'autorisation.

À savoir :

- L'appel et le SMS sont préparés : c'est l'utilisateur qui appuie pour appeler ou envoyer.
- Sur Android, une notification prévue est perdue si le téléphone redémarre.
- Les notifications envoyées par un serveur marchent sur le web, avec `ctx.subscribe_push` : regarde l'exemple `chat`. Dans les applications Android, iPhone et ordinateur, elles ne sont pas encore disponibles.
- Dans le navigateur, certaines fonctions sont limitées. Sur iPhone, les notifications demandent d'ajouter la page à l'écran d'accueil.

`p-rust new essai --template phone` crée une application qui montre toutes ces fonctions.
