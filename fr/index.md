---
layout: base
home: true
lang: fr
title: P-Rust
---
<main id="content">
<div class="hero"><div>
<div markdown="1">
<h1>Écris ton application une seule fois, en Rust</h1>

Tu décris chaque écran en Rust. P-Rust le dessine avec les composants natifs sur Android et iPhone, et dans une page ou une fenêtre partout ailleurs.

```rust
fn view(&self) -> Widget<Msg> {
    screen("Counter", [
        text(self.total).style(Style::Display),
        button("Add").primary().on_click(Msg::Add),
    ])
}
```

<p style="margin-top:26px"><a class="go" href="start.html">Commencer</a> <a class="text" href="todo.html">Construire une liste de tâches</a></p>
</div>
<figure class="demo" data-app="counter"><img src="../img/counter.webp" alt="L'application compteur" width="390" height="660"><figcaption>Ce code, en marche.</figcaption></figure>
</div></div>
<div class="home" markdown="1">

## Ta première application en cinq minutes

Avec [Rust](https://rustup.rs) installé, copie ces lignes dans un terminal :

```
cargo install --git https://github.com/Yagiz243/p-rust p-rust-cli
p-rust new mon-app
cd mon-app
p-rust run web
```

Construis ensuite quelque chose de vrai : une [liste de tâches](todo.html) pour commencer, puis une [boutique en ligne](shop.html) complète. Pour trouver une pièce précise, ouvre les [composants](components.html).

## Une application, six plateformes

Le code reste le même. Seule la commande change :

| Plateforme | Essayer ton application |
|---|---|
| Android | `p-rust run android` |
| iPhone | `p-rust run ios` |
| Web | `p-rust run web` |
| Windows | `p-rust run windows` |
| Mac | `p-rust run mac` |
| Linux | `p-rust run linux` |

P-Rust est jeune. L'API peut encore changer, et les applications ont été essayées sur peu de vrais téléphones.

## Toutes les pages

<div class="cols">
{%- for group in site.data.nav %}
<div><p class="group">{{ group.fr }}</p><ul>
{%- for p in group.pages %}<li><a href="{{ p.slug }}.html">{{ p.fr }}</a></li>{% endfor -%}
</ul></div>
{%- endfor %}
</div>

Des applications terminées, avec leur code, sont dans [p-rust-examples](https://github.com/Yagiz243/p-rust-examples) : une boutique, un réseau social, une messagerie avec son serveur et d'autres.
</div>
</main>
