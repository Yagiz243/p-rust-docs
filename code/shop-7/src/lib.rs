mod art;

use p_rust::http::{Error, Request};
use p_rust::*;
use serde::{Deserialize, Serialize};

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

#[derive(Default, Clone, Copy, PartialEq)]
enum Place {
    #[default]
    Market,
    Cart,
    Orders,
}

/// One line of the cart: a product and how many.
#[derive(Serialize, Deserialize)]
struct Line {
    product: usize,
    quantity: u32,
}

const DELIVERY: u32 = 2000;

/// The Android emulator sees your computer at 10.0.2.2.
const SERVER: &str = if cfg!(target_os = "android") { "http://10.0.2.2:3000" } else { "http://localhost:3000" };

#[derive(Clone, Serialize, Deserialize)]
struct Order {
    number: usize,
    items: u32,
    total: u32,
}

/// What the phone will keep.
#[derive(Default, Serialize, Deserialize)]
struct Saved {
    cart: Vec<Line>,
    orders: Vec<Order>,
    favourites: Vec<usize>,
}

#[derive(Default)]
struct Shop {
    place: Place,
    saved: Saved,
    thanks: bool,
    sending: bool,
    error: Option<&'static str>,
    search: String,
    only_favourites: bool,
    /// The open product, if there is one.
    open: Option<usize>,
    quantity: u32,
}

#[derive(Clone)]
enum Msg {
    Open(usize),
    Close,
    Quantity(u32),
    Go(Place),
    Add(usize, u32),
    Remove(usize),
    Buy,
    Bought(Result<Order, Error>),
    Thanks,
    Search(String),
    Like(usize),
    OnlyFavourites(bool),
}

impl App for Shop {
    type Msg = Msg;

    fn update(&mut self, msg: Msg, ctx: &mut Ctx<Msg>) {
        match msg {
            Msg::Open(n) => {
                self.open = Some(n);
                self.quantity = 1;
            }
            Msg::Close => self.open = None,
            Msg::Quantity(quantity) => self.quantity = quantity,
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
            Msg::Thanks => {
                self.thanks = false;
                self.place = Place::Orders;
            }
            Msg::Search(text) => self.search = text,
            Msg::Like(n) => {
                if self.saved.favourites.contains(&n) {
                    self.saved.favourites.retain(|other| *other != n);
                } else {
                    self.saved.favourites.push(n);
                }
            }
            Msg::OnlyFavourites(yes) => self.only_favourites = yes,
        }
    }

    fn view(&self) -> Widget<Msg> {
        if let Some(n) = self.open {
            return self.product_page(n);
        }
        if self.thanks {
            return self.thanks_page();
        }
        let page = match self.place {
            Place::Market => self.market_page(),
            Place::Cart => self.cart_page(),
            Place::Orders => self.orders_page(),
        };
        page.tabs([
            tab("Market", Icon::Home, self.place == Place::Market, Msg::Go(Place::Market)),
            tab("Cart", Icon::Cart, self.place == Place::Cart, Msg::Go(Place::Cart)).badge(self.count()),
            tab("Orders", Icon::Receipt, self.place == Place::Orders, Msg::Go(Place::Orders)),
        ])
    }

    fn save(&self) -> Option<String> {
        serde_json::to_string(&self.saved).ok()
    }

    fn load(&mut self, saved: &str) {
        if let Ok(saved) = serde_json::from_str::<Saved>(saved) {
            self.saved = saved;
        }
    }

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
}

impl Shop {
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

    fn product_page(&self, n: usize) -> Widget<Msg> {
        let product = &PRODUCTS[n];

        let (heart, label) = if self.saved.favourites.contains(&n) {
            (Icon::Favorite, "Remove from favourites")
        } else {
            (Icon::FavoriteOutline, "Add to favourites")
        };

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
        .action(heart, label, Msg::Like(n))
        .footer([button(format!("Add {}", money(product.price * self.quantity)))
            .primary()
            .on_click(Msg::Add(n, self.quantity))])
    }

    fn count(&self) -> u32 {
        self.saved.cart.iter().map(|line| line.quantity).sum()
    }

    fn subtotal(&self) -> u32 {
        self.saved.cart.iter().map(|line| PRODUCTS[line.product].price * line.quantity).sum()
    }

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

        body.extend(self.error.map(|error| text(error).style(Style::Error)));

        let buy = if self.sending { loading() } else { button("Place the order").primary().on_click(Msg::Buy) };
        screen("Cart", body).footer([buy])
    }

    fn thanks_page(&self) -> Widget<Msg> {
        screen("All set", [
            picture(art::success()).height(180),
            text("Thank you for your order").style(Style::Title).center(),
        ])
        .on_back(Msg::Thanks)
        .footer([button("See my orders").primary().on_click(Msg::Thanks)])
    }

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

    fn tile(&self, n: usize) -> Widget<Msg> {
        let product = &PRODUCTS[n];
        card([
            picture((product.drawing)()).background(Color(product.background)).height(120),
            text(product.name).style(Style::Heading),
            text(money(product.price)).style(Style::Caption),
        ])
        .on_click(Msg::Open(n))
    }
}

export_app!(Shop);

#[cfg(test)]
mod tests {
    use super::*;
    use p_rust::http::Response;

    #[test]
    fn keeps_the_cart_when_the_server_is_down() {
        let mut shop = Shop::default();
        let mut ctx = Ctx::default();
        shop.update(Msg::Add(0, 2), &mut ctx);

        shop.update(Msg::Buy, &mut ctx);
        let (_, msg) = ctx.answer(Response::new(0, ""));
        shop.update(msg, &mut ctx);
        assert!(shop.error.is_some() && shop.count() == 2);

        shop.update(Msg::Buy, &mut ctx);
        let (_, msg) = ctx.answer(Response::new(200, r#"{"number":1,"items":2,"total":5000}"#));
        shop.update(msg, &mut ctx);
        assert!(shop.thanks && shop.count() == 0);
    }
}
