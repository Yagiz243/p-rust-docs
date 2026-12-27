---
title: "bubble"
slug: components/bubble
description: "Un message de discussion: P-Rust `bubble`"
---

Le deuxième argument dit si le message vient de l'utilisateur. Mets `.stick_to_bottom()` sur l'écran pour qu'il suive les nouveaux messages.

```rust
bubble("Where do we meet?", false).at(now() - 600),
bubble("In front of the hall.", true).at(now() - 300).status(3),
bubble("Perfect!", true).at(now()).status(1).quote("Awa", "Where do we meet?"),
```

<figure class="demo flat" data-app="components" data-page="bubble"><img src="../../img/components/bubble.webp" alt="Un message de discussion" width="390" height="258"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>

| Option | Ce que ça fait |
|---|---|
| `.at(seconds)` | heure du message |
| `.status(3)` | coches : 1 envoyé, 2 reçu, 3 lu |
| `.quote("Awa", "text")` | montre le message auquel il répond |
| `.from(name, photo, first, last)` | dit qui l'a écrit, dans un groupe |
| `.note("edited")` | écrit un mot avant l'heure |
| `.on_long(msg)` | envoie un message quand on garde le doigt dessus |
| `.with([..])` | ajoute une photo ou un son dedans |
