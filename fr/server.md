---
title: "Parler à un serveur"
slug: server
description: "Envoie des requêtes HTTP depuis une application en Rust avec P-Rust, et gère les réponses et les erreurs."
---

```rust
use p_rust::http::{Error, Request};

// Dans update :
Msg::Charger => {
    ctx.send(Request::get("https://exemple.com/notes"), |reponse| Msg::Notes(reponse.json()));
}
Msg::Notes(Ok(notes)) => self.notes = notes,
Msg::Notes(Err(Error::Unreachable)) => self.erreur = Some("Pas de connexion.".into()),
Msg::Notes(Err(_)) => self.erreur = Some("Le serveur a eu un problème.".into()),
```

`send` n'attend pas : l'application reste fluide, et la réponse revient plus tard sous forme de message. Il existe
aussi `post`, `put` et `delete`, avec `.json(&valeur)` pour envoyer des données et `.bearer(&jeton)` pour prouver
qui est connecté.

## En temps réel

Une requête ordinaire pose une question et attend la réponse. Pour que le serveur parle quand il veut, comme dans une
discussion, garde une connexion ouverte :

```rust
use p_rust::live::Event;

fn start(&mut self, ctx: &mut Ctx<Msg>) {
    ctx.connect("direct", "wss://exemple.com/direct", Msg::Direct);
}

// Dans update :
Msg::Direct(Event::Open) => ctx.emit("direct", &bonjour),
Msg::Direct(Event::Message(texte)) => { /* un message du serveur */ }
Msg::Direct(Event::Closed) => ctx.after(3000, Msg::Reconnecter),
```

La connexion s'arrête quand l'application est fermée, et le téléphone peut la couper en arrière-plan : au retour,
reconnecte-toi et recharge ce qui a changé. L'exemple [`chat`](https://github.com/Yagiz243/p-rust-examples/tree/main/chat) montre tout cela, avec son serveur. Pour l'essayer, dans le dossier `p-rust-examples` :

```
cargo run -p chat-server
```

puis, dans un autre terminal, `cd chat/app` et `p-rust run web`. Ouvre la page dans deux navigateurs
différents pour parler à deux.
