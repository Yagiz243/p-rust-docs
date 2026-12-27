---
title: "Tutoriel : une boutique en ligne"
slug: shop
description: "Construis une boutique en Rust : produits, panier, commandes, favoris, et un serveur qui vérifie les prix."
---

Tu vas construire un marché qui pourrait vraiment servir : un catalogue, des fiches produit, un panier, des commandes, des favoris, et un serveur qui reçoit les commandes.

Ce tutoriel va plus vite que la [liste de tâches](todo.html). Fais-la d'abord si les messages, `update` et `view` sont nouveaux pour toi.

Voici le résultat. Touche le bouton, puis achète une mangue :

<figure class="demo" data-app="shop-6"><img src="../img/shop-6.webp" alt="L'application du marché" width="390" height="660" loading="lazy"><figcaption>Le marché, écrit en Rust.</figcaption></figure>

## 1. Montrer les produits

```
p-rust new market
cd market
```

Les dessins des fruits sont déjà faits. Enregistre [ce fichier](https://raw.githubusercontent.com/Yagiz243/p-rust-docs/main/code/shop-1/src/art.rs) sous le nom `src/art.rs`. Tu mettras des photos plus tard si tu veux.

Remplace ensuite le contenu de `src/lib.rs` :

```rust
mod art;

use p_rust::*;

struct Product {
    name: &'static str,
    drawing: fn() -> Art,
    background: u32,
    price: u32,
    unit: &'static str,
    about: &'static str,
}

const PRODUCTS: [Product; 6] = [
    Product { name: "Mango", drawing: art::mango, background: 0xffe6b8, price: 1500, unit: "each", about: "Ripe, sweet and juicy." },
    Product { name: "Pineapple", drawing: art::pineapple, background: 0xfdf0bd, price: 3500, unit: "each", about: "Golden inside. Serve it cold." },
    Product { name: "Avocado", drawing: art::avocado, background: 0xdfeebd, price: 1000, unit: "each", about: "Perfect mashed on bread." },
    Product { name: "Tomato", drawing: art::tomato, background: 0xffd9d0, price: 2500, unit: "a basket", about: "Red and firm, ready for the sauce." },
    Product { name: "Fish", drawing: art::fish, background: 0xd3eaf4, price: 9000, unit: "each", about: "Cleaned, ready to grill." },
    Product { name: "Bread", drawing: art::bread, background: 0xf5e3c6, price: 1200, unit: "a loaf", about: "Baked this morning." },
];

/// 12500 becomes "12,500 FC".
fn money(amount: u32) -> String {
    let mut text = amount.to_string();
    let mut place = text.len();
    while place > 3 {
        place -= 3;
        text.insert(place, ',');
    }
    text + " FC"
}

#[derive(Default)]
struct Shop {}

#[derive(Clone)]
enum Msg {}

impl App for Shop {
    type Msg = Msg;

    fn update(&mut self, msg: Msg, _ctx: &mut Ctx<Msg>) {
        match msg {}
    }

    fn view(&self) -> Widget<Msg> {
        let tiles: Vec<_> = (0..PRODUCTS.len()).map(|n| self.tile(n)).collect();
        screen("Market", [grid(tiles)])
    }
}

impl Shop {
    fn tile(&self, n: usize) -> Widget<Msg> {
        let product = &PRODUCTS[n];
        card([
            picture((product.drawing)()).background(Color(product.background)).height(120),
            text(product.name).style(Style::Heading),
            text(money(product.price)).style(Style::Caption),
        ])
    }
}

export_app!(Shop);
```

- `PRODUCTS` est le catalogue. Un prix est un nombre entier de francs, jamais un nombre à virgule : les virgules perdent de petites sommes quand on additionne.
- `money` écrit le prix pour qu'on le lise bien.
- `tile` dessine un produit, et `grid` range les cases.

<figure class="demo" data-app="shop-1"><img src="../img/shop-1.webp" alt="L'application du marché" width="390" height="660" loading="lazy"><figcaption>L'étape 1 en marche.</figcaption></figure>

[Voir le fichier complet de cette étape](https://github.com/Yagiz243/p-rust-docs/blob/main/code/shop-1/src/lib.rs)

## 2. Ouvrir un produit

L'état doit retenir le produit ouvert, et la quantité en train d'être choisie :

```rust
#[derive(Default)]
struct Shop {
    /// The open product, if there is one.
    open: Option<usize>,
    quantity: u32,
}
```

```rust
#[derive(Clone)]
enum Msg {
    Open(usize),
    Close,
    Quantity(u32),
}
```

```rust
match msg {
    Msg::Open(n) => {
        self.open = Some(n);
        self.quantity = 1;
    }
    Msg::Close => self.open = None,
    Msg::Quantity(quantity) => self.quantity = quantity,
}
```

`view` choisit maintenant entre deux pages. La grille passe dans sa propre fonction, `market_page` :

```rust
fn view(&self) -> Widget<Msg> {
    match self.open {
        Some(n) => self.product_page(n),
        None => self.market_page(),
    }
}
```

Voici la fiche d'un produit. Le bouton moins ne reçoit un message qu'au-dessus de 1 : à 1, il est éteint.

```rust
fn product_page(&self, n: usize) -> Widget<Msg> {
    let product = &PRODUCTS[n];

    let mut quantity = stepper(self.quantity).on_more(Msg::Quantity(self.quantity + 1));
    if self.quantity > 1 {
        quantity = quantity.on_less(Msg::Quantity(self.quantity - 1));
    }

    screen(product.name, [
        picture((product.drawing)()).background(Color(product.background)).height(260),
        row([
            column([
                text(money(product.price)).style(Style::Title),
                text(product.unit).style(Style::Caption),
            ]),
            quantity,
        ]),
        text(product.about),
    ])
    .on_back(Msg::Close)
}
```

Enfin, fais réagir chaque case. Dans `tile`, ajoute ceci après le `])` final :

```rust
.on_click(Msg::Open(n))
```

<figure class="demo" data-app="shop-2"><img src="../img/shop-2.webp" alt="L'application du marché" width="390" height="660" loading="lazy"><figcaption>L'étape 2 en marche.</figcaption></figure>

[Voir le fichier complet de cette étape](https://github.com/Yagiz243/p-rust-docs/blob/main/code/shop-2/src/lib.rs)

## 3. Remplir le panier

L'application a maintenant deux endroits, le marché et le panier. Une ligne du panier est un produit et une quantité :

```rust
#[derive(Default, Clone, Copy, PartialEq)]
enum Place {
    #[default]
    Market,
    Cart,
}

/// One line of the cart: a product and how many.
struct Line {
    product: usize,
    quantity: u32,
}

const DELIVERY: u32 = 2000;
```

Ce que le téléphone gardera un jour va dans un groupe à part, `Saved` :

```rust
/// What the phone will keep.
#[derive(Default)]
struct Saved {
    cart: Vec<Line>,
}

#[derive(Default)]
struct Shop {
    place: Place,
    saved: Saved,
    /// The open product, if there is one.
    open: Option<usize>,
    quantity: u32,
}
```

Ajoute les messages, puis ce qu'ils font. Ajouter deux fois le même produit augmente sa ligne :

```rust
Go(Place),
Add(usize, u32),
Remove(usize),
```

```rust
Msg::Go(place) => self.place = place,
Msg::Add(product, quantity) => {
    match self.saved.cart.iter_mut().find(|line| line.product == product) {
        Some(line) => line.quantity += quantity,
        None => self.saved.cart.push(Line { product, quantity }),
    }
    self.open = None;
}
Msg::Remove(product) => {
    if let Some(line) = self.saved.cart.iter_mut().find(|line| line.product == product) {
        line.quantity -= 1;
    }
    self.saved.cart.retain(|line| line.quantity > 0);
}
```

La fiche produit reçoit un bouton qui reste en bas, avec le total de la quantité choisie :

```rust
.footer([button(format!("Add {}", money(product.price * self.quantity)))
    .primary()
    .on_click(Msg::Add(n, self.quantity))])
```

`view` montre l'endroit choisi, avec un menu en bas et le nombre d'articles sur le panier :

```rust
fn view(&self) -> Widget<Msg> {
    if let Some(n) = self.open {
        return self.product_page(n);
    }
    let page = match self.place {
        Place::Market => self.market_page(),
        Place::Cart => self.cart_page(),
    };
    let count: u32 = self.saved.cart.iter().map(|line| line.quantity).sum();
    page.tabs([
        tab("Market", Icon::Home, self.place == Place::Market, Msg::Go(Place::Market)),
        tab("Cart", Icon::Cart, self.place == Place::Cart, Msg::Go(Place::Cart)).badge(count),
    ])
}
```

Le panier recalcule son total à chaque fois, à partir des lignes. Rien à tenir à jour, donc rien ne peut se dérégler :

```rust
fn subtotal(&self) -> u32 {
    self.saved.cart.iter().map(|line| PRODUCTS[line.product].price * line.quantity).sum()
}
```

```rust
fn cart_page(&self) -> Widget<Msg> {
    if self.saved.cart.is_empty() {
        return screen("Cart", [
            text("Your cart is empty").style(Style::Heading),
            button("See the market").primary().on_click(Msg::Go(Place::Market)),
        ]);
    }

    let mut body: Vec<_> = self
        .saved
        .cart
        .iter()
        .map(|line| {
            let product = &PRODUCTS[line.product];
            card([row([
                picture((product.drawing)()).background(Color(product.background)).size(64),
                column([
                    text(product.name).style(Style::Heading),
                    text(money(product.price * line.quantity)).style(Style::Caption),
                ]),
                stepper(line.quantity)
                    .on_less(Msg::Remove(line.product))
                    .on_more(Msg::Add(line.product, 1)),
            ])])
        })
        .collect();

    body.push(card([
        pair("Subtotal", money(self.subtotal())),
        pair("Delivery", money(DELIVERY)),
        divider(),
        pair("Total", money(self.subtotal() + DELIVERY)).strong(),
    ]));

    screen("Cart", body)
}
```

<figure class="demo" data-app="shop-3"><img src="../img/shop-3.webp" alt="L'application du marché" width="390" height="660" loading="lazy"><figcaption>L'étape 3 en marche.</figcaption></figure>

[Voir le fichier complet de cette étape](https://github.com/Yagiz243/p-rust-docs/blob/main/code/shop-3/src/lib.rs)

## 4. Passer la commande

Une commande garde son propre total. Si un prix change demain, la commande d'hier reste la même :

```rust
struct Order {
    number: usize,
    items: u32,
    total: u32,
}
```

Ajoute `orders: Vec<Order>` à `Saved`, `thanks: bool` à `Shop`, `Orders` à `Place`, et les messages `Buy` et `Thanks` :

```rust
Msg::Buy => {
    self.saved.orders.push(Order {
        number: self.saved.orders.len() + 1,
        items: self.count(),
        total: self.subtotal() + DELIVERY,
    });
    self.saved.cart.clear();
    self.thanks = true;
}
Msg::Thanks => {
    self.thanks = false;
    self.place = Place::Orders;
}
```

```rust
fn count(&self) -> u32 {
    self.saved.cart.iter().map(|line| line.quantity).sum()
}
```

Mets le bouton en bas du panier :

```rust
screen("Cart", body).footer([button("Place the order").primary().on_click(Msg::Buy)])
```

Écris ensuite les deux nouvelles pages :

```rust
fn thanks_page(&self) -> Widget<Msg> {
    screen("All set", [
        picture(art::success()).height(180),
        text("Thank you for your order").style(Style::Title).center(),
    ])
    .on_back(Msg::Thanks)
    .footer([button("See my orders").primary().on_click(Msg::Thanks)])
}
```

```rust
fn orders_page(&self) -> Widget<Msg> {
    if self.saved.orders.is_empty() {
        return screen("Orders", [text("You have not ordered anything yet.")]);
    }
    let orders: Vec<_> = self
        .saved
        .orders
        .iter()
        .rev()
        .map(|order| {
            card([
                row([
                    text(format!("Order no. {}", order.number)).style(Style::Heading),
                    tag("Being prepared"),
                ]),
                pair(format!("{} items", order.items), money(order.total)),
            ])
        })
        .collect();
    screen("Orders", orders)
}
```

Relie-les dans `view`. La page de remerciement passe avant les autres :

```rust
if self.thanks {
    return self.thanks_page();
}
```

Ajoute `Place::Orders => self.orders_page()` au `match`, un troisième onglet, et prends `self.count()` pour le nombre affiché sur le panier :

```rust
tab("Orders", Icon::Receipt, self.place == Place::Orders, Msg::Go(Place::Orders)),
```

<figure class="demo" data-app="shop-4"><img src="../img/shop-4.webp" alt="L'application du marché" width="390" height="660" loading="lazy"><figcaption>L'étape 4 en marche.</figcaption></figure>

[Voir le fichier complet de cette étape](https://github.com/Yagiz243/p-rust-docs/blob/main/code/shop-4/src/lib.rs)

## 5. Recherche et favoris

Ajoute `favourites: Vec<usize>` à `Saved`, et à `Shop` les champs `search: String` et `only_favourites: bool`. Les messages sont `Search(String)`, `Like(usize)` et `OnlyFavourites(bool)` :

```rust
Msg::Search(text) => self.search = text,
Msg::Like(n) => {
    if self.saved.favourites.contains(&n) {
        self.saved.favourites.retain(|other| *other != n);
    } else {
        self.saved.favourites.push(n);
    }
}
Msg::OnlyFavourites(yes) => self.only_favourites = yes,
```

Le marché garde les produits qui correspondent, et le dit quand il n'y en a aucun :

```rust
fn market_page(&self) -> Widget<Msg> {
    let wanted = self.search.trim().to_lowercase();
    let tiles: Vec<_> = (0..PRODUCTS.len())
        .filter(|n| PRODUCTS[*n].name.to_lowercase().contains(&wanted))
        .filter(|n| !self.only_favourites || self.saved.favourites.contains(n))
        .map(|n| self.tile(n))
        .collect();

    let results = if tiles.is_empty() {
        text("No product found. Try another word.")
    } else {
        grid(tiles)
    };

    screen("Market", [
        text_field("", &self.search)
            .icon(Icon::Search)
            .placeholder("Search for a product")
            .on_input(Msg::Search),
        chips([
            chip("All", !self.only_favourites, Msg::OnlyFavourites(false)),
            chip("Favourites", self.only_favourites, Msg::OnlyFavourites(true)),
        ]),
        results,
    ])
}
```

Sur la fiche produit, un cœur en haut à droite ajoute ou retire le favori. Ceci va au début de `product_page` :

```rust
let (heart, label) = if self.saved.favourites.contains(&n) {
    (Icon::Favorite, "Remove from favourites")
} else {
    (Icon::FavoriteOutline, "Add to favourites")
};
```

et ceci juste après `.on_back(Msg::Close)` :

```rust
.action(heart, label, Msg::Like(n))
```

<figure class="demo" data-app="shop-5"><img src="../img/shop-5.webp" alt="L'application du marché" width="390" height="660" loading="lazy"><figcaption>L'étape 5 en marche.</figcaption></figure>

[Voir le fichier complet de cette étape](https://github.com/Yagiz243/p-rust-docs/blob/main/code/shop-5/src/lib.rs)

## 6. Tout garder, et choisir les couleurs

Ajoute `use serde::{Deserialize, Serialize};` en haut. Mets `#[derive(Serialize, Deserialize)]` au-dessus de `Line` et `Order`, et `#[derive(Default, Serialize, Deserialize)]` au-dessus de `Saved`. Tout ce qu'il faut garder est déjà dans un seul groupe, donc deux petites fonctions suffisent, dans `impl App for Shop` :

```rust
fn save(&self) -> Option<String> {
    serde_json::to_string(&self.saved).ok()
}
fn load(&mut self, saved: &str) {
    if let Ok(saved) = serde_json::from_str::<Saved>(saved) {
        self.saved = saved;
    }
}
```

Donne son vert au marché :

```rust
fn theme(&self) -> Theme {
    Theme {
        light: Palette {
            background: Color(0xf5f6f1),
            surface: Color(0xffffff),
            text: Color(0x14231c),
            accent: Color(0x0e4b33),
            on_accent: Color(0xffffff),
        },
        dark: Palette {
            background: Color(0x0c1511),
            surface: Color(0x18241e),
            text: Color(0xeef4ef),
            accent: Color(0x8ddcab),
            on_accent: Color(0x07281a),
        },
        radius: 20,
        font: Font::Sans,
    }
}
```

Une boutique manipule de l'argent : teste les calculs.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_the_money() {
        let mut shop = Shop::default();
        let mut ctx = Ctx::default();
        shop.update(Msg::Add(0, 2), &mut ctx);
        shop.update(Msg::Add(5, 1), &mut ctx);
        shop.update(Msg::Remove(0), &mut ctx);
        assert_eq!(shop.subtotal(), 1500 + 1200);

        shop.update(Msg::Buy, &mut ctx);
        assert_eq!(shop.saved.orders[0].total, 4700);
        assert!(shop.saved.cart.is_empty());
    }
}
```

[Voir le fichier complet de cette étape](https://github.com/Yagiz243/p-rust-docs/blob/main/code/shop-6/src/lib.rs)

## 7. Recevoir les commandes sur un serveur

Pour l'instant, la commande reste sur le téléphone. Une vraie boutique doit la recevoir. Crée un deuxième projet à côté du premier :

```
cargo new shop-server
```

Dans son `Cargo.toml` :

```toml
[dependencies]
axum = "0.8"
serde = { version = "1", features = ["derive"] }
tokio = { version = "1", features = ["macros", "net", "rt-multi-thread"] }
tower-http = { version = "0.6", features = ["cors"] }
```

Et dans `src/main.rs` :

```rust
use axum::{http::StatusCode, routing::post, Json, Router};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicUsize, Ordering};
use tower_http::cors::CorsLayer;

/// The real prices are here, in the same order as in the app.
const PRICES: [u32; 6] = [1500, 3500, 1000, 2500, 9000, 1200];
const DELIVERY: u32 = 2000;

static LAST: AtomicUsize = AtomicUsize::new(0);

#[derive(Deserialize)]
struct Line {
    product: usize,
    quantity: u32,
}

#[derive(Serialize)]
struct Order {
    number: usize,
    items: u32,
    total: u32,
}

async fn order(Json(cart): Json<Vec<Line>>) -> Result<Json<Order>, StatusCode> {
    let mut items = 0;
    let mut total = DELIVERY;
    for line in &cart {
        let price = PRICES.get(line.product).ok_or(StatusCode::BAD_REQUEST)?;
        if !(1..=99).contains(&line.quantity) || cart.len() > PRICES.len() {
            return Err(StatusCode::BAD_REQUEST);
        }
        items += line.quantity;
        total += price * line.quantity;
    }
    if items == 0 {
        return Err(StatusCode::BAD_REQUEST);
    }
    let number = LAST.fetch_add(1, Ordering::Relaxed) + 1;
    println!("Order no. {number}: {items} items, {total} FC");
    Ok(Json(Order { number, items, total }))
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/orders", post(order)).layer(CorsLayer::permissive());
    let door = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("The shop is open: http://localhost:3000");
    axum::serve(door, app).await.unwrap();
}
```

L'application envoie les produits et les quantités, **jamais les prix**. N'importe qui peut modifier ce qu'une application envoie : le serveur prend donc ses propres prix et calcule le total.

Lance-le, et laisse-le tourner :

```
cargo run
```

Dans l'application, importe les requêtes et donne l'adresse du serveur :

```rust
use p_rust::http::{Error, Request};
```

```rust
/// The Android emulator sees your computer at 10.0.2.2.
const SERVER: &str = if cfg!(target_os = "android") { "http://10.0.2.2:3000" } else { "http://localhost:3000" };
```

Ajoute `sending: bool` et `error: Option<&'static str>` à `Shop`, `Bought(Result<Order, Error>)` à `Msg`, et `Clone` au `derive` de `Order`. Dans `update`, renomme `_ctx` en `ctx`. `Buy` envoie maintenant le panier, et la commande revient dans `Bought` :

```rust
Msg::Buy => {
    if !self.sending {
        self.sending = true;
        self.error = None;
        let request = Request::post(format!("{SERVER}/orders")).json(&self.saved.cart);
        ctx.send(request, |response| Msg::Bought(response.json()));
    }
}
Msg::Bought(Ok(order)) => {
    self.sending = false;
    self.saved.orders.push(order);
    self.saved.cart.clear();
    self.thanks = true;
}
Msg::Bought(Err(error)) => {
    self.sending = false;
    self.error = Some(match error {
        Error::Unreachable => "No connection. Your cart is kept, try again.",
        _ => "The shop could not take this order.",
    });
}
```

Si le réseau lâche, le panier est toujours là. `sending` empêche de commander deux fois en touchant deux fois. Montre les deux à la fin de `cart_page` :

```rust
body.extend(self.error.map(|error| text(error).style(Style::Error)));

let buy = if self.sending { loading() } else { button("Place the order").primary().on_click(Msg::Buy) };
screen("Cart", body).footer([buy])
```

<figure class="demo"><img src="../img/shop-7.webp" alt="Le panier, avec le message d'erreur" width="390" height="660" loading="lazy"><figcaption>Sans serveur : le panier est gardé.</figcaption></figure>

[Voir le fichier complet de cette étape](https://github.com/Yagiz243/p-rust-docs/blob/main/code/shop-7/src/lib.rs)

## 8. Avant d'ouvrir une vraie boutique

- **Des comptes.** Tes clients doivent se connecter pour retrouver leurs commandes sur un autre téléphone. [Faire le backend](backend.html) l'explique, et l'exemple `notes` contient le code complet.
- **Une base de données.** Ce serveur oublie tout quand il s'arrête. Garde les commandes dans SQLite ou PostgreSQL.
- **HTTPS.** Android refuse une adresse en `http://`, sauf ton propre ordinateur pendant le développement. La plupart des hébergeurs fournissent HTTPS.
- **Le paiement.** N'écris jamais un numéro de carte ou un code mobile money dans ton application ou ta base. Passe par un prestataire de paiement : ton serveur lui demande un paiement, le client confirme sur la page du prestataire ou dans le menu de son téléphone, et le prestataire prévient ton serveur quand l'argent est arrivé. C'est seulement là que la commande est payée.
- **Des photos.** Remplace `picture(..)` par `photo_at(adresse)` pour montrer de vrais produits.

Mets ensuite l'application sur les téléphones avec [Android et Play Store](android.html).

L'[exemple `shop`](https://github.com/Yagiz243/p-rust-examples/tree/main/shop) va un peu plus loin, avec des rayons, une page de connexion et un profil.
