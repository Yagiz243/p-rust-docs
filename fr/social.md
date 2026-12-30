---
title: "Un réseau social"
slug: social
description: "Construis un fil d'actualité en Rust avec P-Rust, avec le code de chaque partie."
---

| Besoin | Code |
|---|---|
| Une publication posée à plat | `card([..]).flat()`, puis `divider()` |
| Une photo qui réagit à une et deux touches | `photo_at(url).ratio(4.0, 5.0).on_click(msg).on_double(msg)` |
| Plusieurs photos, avec « 1/3 » | `strip(0, [..]).paged()` |
| Une vidéo qui se lance sans le son | `video(url).ratio(4.0, 5.0).quiet()` |
| Un cœur avec son nombre | `icon_button(icone, "J'aime").plain().small().count("12").active(aime)` |
| Des ronds de stories | `strip(74, [photo_at(url).size(60).round().ring(true), ..])` |
| Une story plein écran | `screen("Story", [story(StoryPage { .. })])` |
| Des vidéos plein écran | `reels([reel(url).with([..]).action(icone, "Plus", false, msg)])` |
| Une galerie serrée | `grid([..]).columns(3).tight()` |
| Des badges de couleur après un nom | `text(nom).badges([Color(0x1d8fe0)])` |
| Une page de profil | `banner(Some(couverture), Some(photo), nom)` |
| Un calendrier | `calendar("Janvier 2027", 4, jours).arrows(None, Some(msg))` |
| Une courbe | `curve([3.0, 5.0, 9.0], "1 déc.", "31 déc.")` |
| Une carte avec plusieurs points | `pin_map([pin(latitude, longitude, nom, choisi, msg)])` |
| Charger la suite d'une liste | `loading().on_seen(Msg::Suite)` en dernier |
| Tirer la page pour l'actualiser | `ecran.on_refresh(msg)` |
| Un bouton rond qui flotte | `ecran.floating(Icon::Add, "Créer", msg)` |
| Un panneau qui monte du bas | `ecran.sheet([..], Msg::Fermer)` |
| Un petit message qui passe | `ecran.notice("Enregistré")`, puis `ctx.after(2500, Msg::Effacer)` |

Dans une discussion, une `bubble` peut répondre à une autre, montrer son auteur et ouvrir un menu :

```rust
bubble("J'apporte les fleurs.", true)
    .at(heure)
    .status(3)                               // 1 envoyé, 2 reçu, 3 lu
    .quote("Awa", "Devant la salle, à 14 h.")
    .note("modifié")
    .on_long(Msg::Menu)                      // garder le doigt dessus
```

Dans un groupe, `.from(nom, photo, premier, dernier)` montre le nom sur le premier message d'une suite et la photo à
côté du dernier.

L'exemple [`showcase`](https://github.com/Yagiz243/p-rust-examples/tree/main/showcase) réunit tout cela dans une seule application. Pour la voir :

```
git clone https://github.com/Yagiz243/p-rust-examples
cd p-rust-examples/showcase
p-rust run web
```
