---
title: "Tutorial: an online shop"
slug: shop
description: "Build an online shop in Rust: products, cart, orders, favourites, and a server that checks the prices."
---

You will build a market you could really use: a catalogue, product pages, a cart, orders, favourites, and a server that receives the orders.

It goes faster than the [to-do list](todo.html). Do that one first if messages, `update` and `view` are new to you.

This is the result. Touch the button, then buy a mango:

<figure class="demo" data-app="shop-6"><img src="../img/shop-6.webp" alt="The market app" width="390" height="660" loading="lazy"><figcaption>The market, written in Rust.</figcaption></figure>

## 1. Show the products

```
p-rust new market
cd market
```

The drawings of the fruit are already made. Save [this file](https://raw.githubusercontent.com/Yagiz243/p-rust-docs/main/code/shop-1/src/art.rs) as `src/art.rs`. You will use photos later if you like.

Then replace the content of `src/lib.rs`:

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

- `PRODUCTS` is the catalogue. A price is a whole number of francs, never a decimal number: decimals lose small amounts when you add them up.
- `money` writes the price for people to read.
- `tile` draws one product, and `grid` places the tiles.

<figure class="demo" data-app="shop-1"><img src="../img/shop-1.webp" alt="The market app" width="390" height="660" loading="lazy"><figcaption>Step 1 running.</figcaption></figure>

[See the complete file for this step](https://github.com/Yagiz243/p-rust-docs/blob/main/code/shop-1/src/lib.rs)

## 2. Open a product

The state must remember which product is open, and the quantity being chosen:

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

`view` now chooses between two pages. The grid moves to a function of its own, `market_page`:

```rust
fn view(&self) -> Widget<Msg> {
    match self.open {
        Some(n) => self.product_page(n),
        None => self.market_page(),
    }
}
```

Here is the page of a product. The minus button gets a message only above 1, so it is off at 1:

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

Last, make each tile react. In `tile`, add this after the closing `])`:

```rust
.on_click(Msg::Open(n))
```

<figure class="demo" data-app="shop-2"><img src="../img/shop-2.webp" alt="The market app" width="390" height="660" loading="lazy"><figcaption>Step 2 running.</figcaption></figure>

[See the complete file for this step](https://github.com/Yagiz243/p-rust-docs/blob/main/code/shop-2/src/lib.rs)

## 3. Fill the cart

The app now has two places, the market and the cart. A line of the cart is a product and a quantity:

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

What the phone will keep one day goes in its own group, `Saved`:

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

Add the messages, then what they do. Adding the same product twice increases its line:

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

The product page gets a button that stays at the bottom, with the total for the chosen quantity:

```rust
.footer([button(format!("Add {}", money(product.price * self.quantity)))
    .primary()
    .on_click(Msg::Add(n, self.quantity))])
```

`view` shows the current place, with a menu at the bottom and the number of items on the cart:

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

The cart computes its total each time from the lines. Nothing to keep up to date, so nothing can go wrong:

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

<figure class="demo" data-app="shop-3"><img src="../img/shop-3.webp" alt="The market app" width="390" height="660" loading="lazy"><figcaption>Step 3 running.</figcaption></figure>

[See the complete file for this step](https://github.com/Yagiz243/p-rust-docs/blob/main/code/shop-3/src/lib.rs)

## 4. Place the order

An order keeps its own total. If a price changes tomorrow, yesterday's order stays the same:

```rust
struct Order {
    number: usize,
    items: u32,
    total: u32,
}
```

Add `orders: Vec<Order>` to `Saved`, `thanks: bool` to `Shop`, `Orders` to `Place`, and the messages `Buy` and `Thanks`:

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

Put the button at the bottom of the cart:

```rust
screen("Cart", body).footer([button("Place the order").primary().on_click(Msg::Buy)])
```

Then write the two new pages:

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

Connect them in `view`. The thank-you page comes before the others:

```rust
if self.thanks {
    return self.thanks_page();
}
```

Add `Place::Orders => self.orders_page()` to the `match`, a third tab, and use `self.count()` for the badge of the cart:

```rust
tab("Orders", Icon::Receipt, self.place == Place::Orders, Msg::Go(Place::Orders)),
```

<figure class="demo" data-app="shop-4"><img src="../img/shop-4.webp" alt="The market app" width="390" height="660" loading="lazy"><figcaption>Step 4 running.</figcaption></figure>

[See the complete file for this step](https://github.com/Yagiz243/p-rust-docs/blob/main/code/shop-4/src/lib.rs)

## 5. Search and favourites

Add `favourites: Vec<usize>` to `Saved`, and to `Shop` the fields `search: String` and `only_favourites: bool`. The messages are `Search(String)`, `Like(usize)` and `OnlyFavourites(bool)`:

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

The market keeps the products that match, and says so when there are none:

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

On the product page, a heart at the top right adds or removes the favourite. This goes at the start of `product_page`:

```rust
let (heart, label) = if self.saved.favourites.contains(&n) {
    (Icon::Favorite, "Remove from favourites")
} else {
    (Icon::FavoriteOutline, "Add to favourites")
};
```

and this just after `.on_back(Msg::Close)`:

```rust
.action(heart, label, Msg::Like(n))
```

<figure class="demo" data-app="shop-5"><img src="../img/shop-5.webp" alt="The market app" width="390" height="660" loading="lazy"><figcaption>Step 5 running.</figcaption></figure>

[See the complete file for this step](https://github.com/Yagiz243/p-rust-docs/blob/main/code/shop-5/src/lib.rs)

## 6. Keep everything, and choose the colours

Add `use serde::{Deserialize, Serialize};` at the top. Put `#[derive(Serialize, Deserialize)]` above `Line` and `Order`, and `#[derive(Default, Serialize, Deserialize)]` above `Saved`. Because everything to keep is already in one group, two short functions are enough, in `impl App for Shop`:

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

Give the market its green:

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

A shop handles money, so test the arithmetic:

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

[See the complete file for this step](https://github.com/Yagiz243/p-rust-docs/blob/main/code/shop-6/src/lib.rs)

## 7. Receive the orders on a server

Until now, the order stays on the phone. A real shop must receive it. Create a second project beside the first:

```
cargo new shop-server
```

In its `Cargo.toml`:

```toml
[dependencies]
axum = "0.8"
serde = { version = "1", features = ["derive"] }
tokio = { version = "1", features = ["macros", "net", "rt-multi-thread"] }
tower-http = { version = "0.6", features = ["cors"] }
```

And in `src/main.rs`:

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

The app sends the products and the quantities, **never the prices**. Anyone can change what an app sends, so the server uses its own prices and computes the total.

Start it, and leave it running:

```
cargo run
```

In the app, import the requests and give the address of the server:

```rust
use p_rust::http::{Error, Request};
```

```rust
/// The Android emulator sees your computer at 10.0.2.2.
const SERVER: &str = if cfg!(target_os = "android") { "http://10.0.2.2:3000" } else { "http://localhost:3000" };
```

Add `sending: bool` and `error: Option<&'static str>` to `Shop`, `Bought(Result<Order, Error>)` to `Msg`, and `Clone` to the `derive` of `Order`. In `update`, rename `_ctx` to `ctx`. `Buy` now sends the cart, and the order comes back in `Bought`:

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

If the network fails, the cart is still there. `sending` stops a second tap from ordering twice. Show both at the end of `cart_page`:

```rust
body.extend(self.error.map(|error| text(error).style(Style::Error)));

let buy = if self.sending { loading() } else { button("Place the order").primary().on_click(Msg::Buy) };
screen("Cart", body).footer([buy])
```

<figure class="demo"><img src="../img/shop-7.webp" alt="The cart, with the error message" width="390" height="660" loading="lazy"><figcaption>Without a server: the cart is kept.</figcaption></figure>

[See the complete file for this step](https://github.com/Yagiz243/p-rust-docs/blob/main/code/shop-7/src/lib.rs)

## 8. Before you open a real shop

- **Accounts.** Your customers need to sign in to find their orders on another phone. [Write the backend](backend.html) explains it, and the `notes` example has the complete code.
- **A database.** This server forgets everything when it stops. Store the orders in SQLite or PostgreSQL.
- **HTTPS.** Android refuses an address in `http://`, except your own computer during development. Most hosts provide HTTPS.
- **Payment.** Never write a card number or a mobile money code in your app or your database. Use a payment provider: your server asks it for a payment, the customer confirms on the provider's page or phone menu, and the provider tells your server when the money has arrived. Only then is the order paid.
- **Photos.** Replace `picture(..)` with `photo_at(address)` to show real products.

Then put the app on phones with [Android and Google Play](android.html).

The [`shop` example](https://github.com/Yagiz243/p-rust-examples/tree/main/shop) goes a little further, with aisles, a sign-in page and a profile.
