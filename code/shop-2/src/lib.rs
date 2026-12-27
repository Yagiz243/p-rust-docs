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
struct Shop {
    /// The open product, if there is one.
    open: Option<usize>,
    quantity: u32,
}

#[derive(Clone)]
enum Msg {
    Open(usize),
    Close,
    Quantity(u32),
}

impl App for Shop {
    type Msg = Msg;

    fn update(&mut self, msg: Msg, _ctx: &mut Ctx<Msg>) {
        match msg {
            Msg::Open(n) => {
                self.open = Some(n);
                self.quantity = 1;
            }
            Msg::Close => self.open = None,
            Msg::Quantity(quantity) => self.quantity = quantity,
        }
    }

    fn view(&self) -> Widget<Msg> {
        match self.open {
            Some(n) => self.product_page(n),
            None => self.market_page(),
        }
    }
}

impl Shop {
    fn market_page(&self) -> Widget<Msg> {
        let tiles: Vec<_> = (0..PRODUCTS.len()).map(|n| self.tile(n)).collect();
        screen("Market", [grid(tiles)])
    }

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
