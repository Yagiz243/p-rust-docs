//! Every component, one page each. The documentation takes its code from here.
use p_rust::*;

const PHOTOS: &str = "https://yagiz243.github.io/p-rust-examples/showcase/images";

/// The pages, in the order of the menu.
const PAGES: [&str; 41] = [
    "text", "pair", "tag", "avatar", "time", "progress", "loading", "divider", "button", "icon_button", "chips",
    "stepper", "switch", "menu_item", "search_bar", "text_field", "checkbox", "slider", "select", "date_field",
    "row", "card", "list", "grid", "strip", "wrap", "reveal", "photo_at", "picture", "audio", "video", "pin_map",
    "bubble", "banner", "people", "calendar", "curve", "screen", "tabs", "dialog", "sheet",
];

#[derive(Default)]
struct Components {
    page: Option<usize>,
    tab: usize,
    liked: bool,
    on: bool,
    open: bool,
    asking: bool,
    quantity: u32,
    weight: f64,
    city: Option<usize>,
    day: String,
    time: String,
    name: String,
    picked: Option<usize>,
    saved: bool,
}

#[derive(Clone)]
enum Msg {
    Go(Option<usize>),
    Tab(usize),
    Like,
    Switch,
    Open(bool),
    Ask(bool),
    Quantity(u32),
    Weight(f64),
    City(usize),
    Day(String),
    Time(String),
    Name(String),
    Pick(usize),
    Save,
}

fn photo(n: usize) -> String {
    format!("{PHOTOS}/{n}.jpg")
}

fn sun() -> Art {
    // <picture_art>
    Art {
        width: 100.0,
        height: 60.0,
        shapes: vec![
            Shape::ellipse(50.0, 34.0, 18.0, 18.0, 0xffb42e),
            Shape::path("M0 44 C25 34 40 54 60 46 C78 39 90 46 100 42 L100 60 L0 60 Z", 0x3a9a5b),
        ],
    }
    // </picture_art>
}

impl Components {
    fn body(&self, page: &str) -> Vec<Widget<Msg>> {
        match page {
            "text" => vec![
                // <text>
                text("Kinshasa").style(Style::Title),
                text("The capital sits on the south bank of the river."),
                text("Updated this morning").style(Style::Caption),
                text("No connection").style(Style::Error),
                text("Awa").style(Style::Heading).verified(true),
                // </text>
            ],
            "pair" => vec![
                // <pair>
                pair("Subtotal", "12,000 FC"),
                pair("Delivery", "2,000 FC"),
                pair("Total", "14,000 FC").strong(),
                // </pair>
            ],
            "tag" => vec![wrap([
                // <tag>
                tag("Paid"),
                tag("Late").tint(Color(0xc2410c)),
                tag("Kinshasa").icon(Icon::Place),
                // </tag>
            ])],
            "avatar" => vec![
                // <avatar>
                row([avatar("Awa Mbala"), text("Awa Mbala").style(Style::Heading)]),
                // </avatar>
            ],
            "time" => vec![
                // <time>
                time(now() - 60),
                time(now() - 3 * 86400),
                // </time>
            ],
            "progress" => vec![
                // <progress>
                progress(0.6),
                text("3 steps out of 5").style(Style::Caption),
                // </progress>
            ],
            "loading" => vec![
                // <loading>
                loading(),
                // </loading>
            ],
            "divider" => vec![
                // <divider>
                text("Above"),
                divider(),
                text("Below"),
                // </divider>
            ],
            "button" => vec![
                // <button>
                button("Save").primary().on_click(Msg::Save),
                button("Not now").on_click(Msg::Save),
                button("Follow").small().solid().on_click(Msg::Save),
                button("Send").icon(Icon::Send).on_click(Msg::Save),
                button("Disabled"),
                // </button>
            ],
            "icon_button" => vec![row([
                // <icon_button>
                icon_button(Icon::Favorite, "Like").count(if self.liked { "13" } else { "12" }).active(self.liked).on_click(Msg::Like),
                icon_button(Icon::Bell, "Notifications").dot(3).on_click(Msg::Save),
                icon_button(Icon::Send, "Send").primary().on_click(Msg::Save),
                // </icon_button>
            ])],
            "chips" => vec![
                // <chips>
                chips([
                    chip("All", self.tab == 0, Msg::Tab(0)),
                    chip("Fruit", self.tab == 1, Msg::Tab(1)),
                    chip("Bread", self.tab == 2, Msg::Tab(2)),
                ]),
                // </chips>
            ],
            "stepper" => vec![row([
                text("Mangoes"),
                // <stepper>
                stepper(self.quantity)
                    .on_less(Msg::Quantity(self.quantity.saturating_sub(1)))
                    .on_more(Msg::Quantity(self.quantity + 1)),
                // </stepper>
            ])],
            "switch" => vec![
                // <switch>
                switch("Notifications", self.on).on_toggle(Msg::Switch),
                // </switch>
            ],
            "menu_item" => vec![
                // <menu_item>
                menu_item(Icon::Receipt, "My orders", 3).on_click(Msg::Save),
                menu_item(Icon::Settings, "Settings", "").on_click(Msg::Save),
                // </menu_item>
            ],
            "search_bar" => vec![
                // <search_bar>
                search_bar("What are you looking for?", "Kinshasa, any date").on_click(Msg::Save),
                // </search_bar>
            ],
            "text_field" => vec![
                // <text_field>
                text_field("Name", &self.name).placeholder("Awa").on_input(Msg::Name).on_submit(Msg::Save),
                text_field("Password", "").password().on_input(Msg::Name),
                text_field("Message", "").multiline().on_input(Msg::Name),
                // </text_field>
            ],
            "checkbox" => vec![
                // <checkbox>
                checkbox("I accept the conditions", self.on).on_toggle(Msg::Switch),
                // </checkbox>
            ],
            "slider" => vec![
                // <slider>
                slider("Luggage", self.weight, 0.0..=40.0).step(5.0).unit("kg").on_change(Msg::Weight),
                // </slider>
            ],
            "select" => vec![
                // <select>
                select("City", ["Kinshasa", "Matadi", "Goma"], self.city).on_select(Msg::City),
                // </select>
            ],
            "date_field" => vec![
                // <date_field>
                date_field("Departure day", &self.day).on_input(Msg::Day),
                time_field("Departure time", &self.time).on_input(Msg::Time),
                // </date_field>
            ],
            "row" => vec![
                // <row>
                row([
                    avatar("Ben"),
                    column([text("Ben").style(Style::Heading), text("See you on Saturday!").style(Style::Caption)]),
                    tag("2"),
                ]),
                // </row>
            ],
            "card" => vec![
                // <card>
                card([text("Mango").style(Style::Heading), text("1,500 FC each")]).on_click(Msg::Save),
                card([text("Fresh fruit").style(Style::Title), text("Until Sunday.")]).primary(),
                card([text("Selected")]).chosen(),
                // </card>
            ],
            "list" => vec![
                // <list>
                list([
                    item("Install Rust", true).on_toggle(Msg::Switch).on_click(Msg::Save),
                    item("Write my first app", self.on).on_toggle(Msg::Switch).on_click(Msg::Save),
                ]),
                // </list>
            ],
            "grid" => vec![
                // <grid>
                grid([
                    card([text("128").style(Style::Title), text("followers")]),
                    card([text("42").style(Style::Title), text("events")]),
                ]),
                // </grid>
            ],
            "strip" => vec![
                // <strip>
                strip(150, (1..=5).map(|n| photo_at(photo(n)).ratio(3.0, 4.0)).collect::<Vec<_>>()),
                // </strip>
            ],
            "wrap" => vec![
                // <wrap>
                wrap(["Photo", "Music", "Decoration", "Food", "Transport", "Flowers"].map(tag)),
                // </wrap>
            ],
            "reveal" => vec![
                // <reveal>
                switch("Round trip", self.open).on_toggle(Msg::Open(!self.open)),
                reveal(self.open, [date_field("Return day", &self.day).on_input(Msg::Day)]),
                // </reveal>
            ],
            "photo_at" => vec![
                // <photo_at>
                photo_at(photo(3)).ratio(4.0, 3.0).overlay("Wedding", "12 photos").favorite(self.liked, Msg::Like),
                row([
                    photo_at(photo(1)).size(64).round().ring(true),
                    photo_at("").size(64).round().fallback("Awa"),
                ]),
                // </photo_at>
            ],
            "picture" => vec![
                // <picture>
                picture(sun()).background(Color(0xd3eaf4)).height(180),
                // </picture>
            ],
            "audio" => vec![
                // <audio>
                audio("https://example.com/voice.m4a", 12),
                // </audio>
            ],
            "video" => vec![
                // <video>
                video(format!("{PHOTOS}/one.mp4")).ratio(4.0, 3.0).quiet(),
                // </video>
            ],
            "pin_map" => vec![
                // <pin_map>
                pin_map([
                    pin(-4.325, 15.322, "Studio", self.picked == Some(0), Msg::Pick(0)),
                    pin(-4.350, 15.270, "Hall", self.picked == Some(1), Msg::Pick(1)),
                ])
                .height(300),
                // </pin_map>
            ],
            "bubble" => vec![
                // <bubble>
                bubble("Where do we meet?", false).at(now() - 600),
                bubble("In front of the hall.", true).at(now() - 300).status(3),
                bubble("Perfect!", true).at(now()).status(1).quote("Awa", "Where do we meet?"),
                // </bubble>
            ],
            "banner" => vec![
                // <banner>
                banner(Some(&photo(4)), Some(&photo(1)), "Awa Decor"),
                text("Awa Decor").style(Style::Title).verified(true),
                // </banner>
            ],
            "people" => vec![
                // <people>
                people([(Some(photo(1)), "Awa".into()), (Some(photo(2)), "Ben".into()), (None, "Chris".into())], "with Awa and 2 others"),
                // </people>
            ],
            "calendar" => {
                // <calendar>
                let days = (0..31).map(|day| match day {
                    day if self.picked == Some(day) => (DayLook::Selected, Some(Msg::Pick(day))),
                    0..=8 => (DayLook::Past, None),
                    12 | 13 => (DayLook::Closed, None),
                    _ => (DayLook::Free, Some(Msg::Pick(day))),
                });
                let month = calendar("January 2027", 4, days).arrows(None, Some(Msg::Save));
                // </calendar>
                vec![month]
            }
            "curve" => vec![
                // <curve>
                curve([3.0, 5.0, 4.0, 9.0, 12.0, 10.0, 18.0], "1 Jan", "7 Jan"),
                // </curve>
            ],
            _ => Vec::new(),
        }
    }

    /// The components that are a whole screen.
    fn whole(&self, page: &str) -> Option<Widget<Msg>> {
        Some(match page {
            // <screen>
            "screen" => screen("Mango", [text("Ripe, sweet and juicy.")])
                .subtitle("1,500 FC each")
                .on_back(Msg::Go(None))
                .action(Icon::FavoriteOutline, "Add to favourites", Msg::Like)
                .footer([button("Add to the cart").primary().on_click(Msg::Save)]),
            // </screen>
            // <tabs>
            "tabs" => screen("Home", [text("The content of the selected tab.")]).tabs([
                tab("Home", Icon::Home, self.tab == 0, Msg::Tab(0)),
                tab("Messages", Icon::Chat, self.tab == 1, Msg::Tab(1)).badge(2),
                tab("Profile", Icon::Person, self.tab == 2, Msg::Tab(2)),
            ]),
            // </tabs>
            "dialog" => {
                // <dialog>
                let page = screen("Task", [button("Delete").on_click(Msg::Ask(true))]);
                if self.asking {
                    page.dialog(dialog("Delete this task?", "You cannot undo this.", ("Delete", Msg::Ask(false)), ("Keep it", Msg::Ask(false))))
                } else {
                    page
                }
                // </dialog>
            }
            "sheet" => {
                // <sheet>
                let page = screen("Post", [text("A day of work.")]).floating(Icon::Add, "Create", Msg::Open(true));
                let page = if self.saved { page.notice("Saved") } else { page };
                if self.open {
                    page.sheet([menu_item(Icon::Send, "Share", "").on_click(Msg::Save)], Msg::Open(false))
                } else {
                    page
                }
                // </sheet>
            }
            _ => return None,
        })
    }
}

impl App for Components {
    type Msg = Msg;

    fn update(&mut self, msg: Msg, _ctx: &mut Ctx<Msg>) {
        self.saved = false;
        match msg {
            Msg::Go(page) => self.page = page,
            Msg::Tab(n) => self.tab = n,
            Msg::Like => self.liked = !self.liked,
            Msg::Switch => self.on = !self.on,
            Msg::Open(open) => self.open = open,
            Msg::Ask(asking) => self.asking = asking,
            Msg::Quantity(n) => self.quantity = n,
            Msg::Weight(kilos) => self.weight = kilos,
            Msg::City(n) => self.city = Some(n),
            Msg::Day(day) => self.day = day,
            Msg::Time(time) => self.time = time,
            Msg::Name(name) => self.name = name,
            Msg::Pick(n) => self.picked = Some(n),
            Msg::Save => {
                self.saved = true;
                self.open = false;
            }
        }
    }

    fn view(&self) -> Widget<Msg> {
        let Some(name) = self.page.and_then(|n| PAGES.get(n)) else {
            let rows: Vec<_> = PAGES.iter().enumerate().map(|(n, name)| menu_item(Icon::Settings, name, "").on_click(Msg::Go(Some(n)))).collect();
            return screen("Components", rows);
        };
        self.whole(name).unwrap_or_else(|| screen(name, self.body(name)))
    }

    /// The documentation opens the app on the right page.
    fn load(&mut self, saved: &str) {
        self.page = PAGES.iter().position(|name| *name == saved);
    }

    fn theme(&self) -> Theme {
        Theme {
            light: Palette { background: Color(0xf4f8fb), surface: Color(0xffffff), text: Color(0x0b2636), accent: Color(0x0a5f96), on_accent: Color(0xffffff) },
            dark: Palette { background: Color(0x071a25), surface: Color(0x0f2c3d), text: Color(0xe8f2f8), accent: Color(0x7fcbf8), on_accent: Color(0x06202e) },
            radius: 14,
            font: Font::Sans,
        }
    }
}

export_app!(Components);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_has_a_component() {
        for name in PAGES {
            let mut app = Components::default();
            app.load(name);
            assert!(app.page.is_some() && (app.whole(name).is_some() || !app.body(name).is_empty()), "{name}");
        }
    }
}
