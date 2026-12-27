---
layout: base
home: true
lang: en
title: P-Rust
---
<main id="content">
<div class="hero"><div>
<div markdown="1">
<h1>Write your app once, in Rust</h1>

You describe each screen in Rust. P-Rust draws it with native components on Android and iPhone, and in a page or a window everywhere else.

```rust
fn view(&self) -> Widget<Msg> {
    screen("Counter", [
        text(self.total).style(Style::Display),
        button("Add").primary().on_click(Msg::Add),
    ])
}
```

<p style="margin-top:26px"><a class="go" href="en/start.html">Get started</a> <a class="text" href="en/todo.html">Build a to-do list</a></p>
</div>
<figure class="demo" data-app="counter"><img src="img/counter.webp" alt="The counter app" width="390" height="660"><figcaption>This code, running.</figcaption></figure>
</div></div>
<div class="home" markdown="1">

## Your first app in five minutes

With [Rust](https://rustup.rs) installed, copy these lines into a terminal:

```
cargo install --git https://github.com/Yagiz243/p-rust p-rust-cli
p-rust new my-app
cd my-app
p-rust run web
```

Then build something real: a [to-do list](en/todo.html) for a start, then a complete [online shop](en/shop.html). To find a building block, open the [components](en/components.html).

## One app, six platforms

The code stays the same. Only the command changes:

| Platform | Try your app |
|---|---|
| Android | `p-rust run android` |
| iPhone | `p-rust run ios` |
| Web | `p-rust run web` |
| Windows | `p-rust run windows` |
| Mac | `p-rust run mac` |
| Linux | `p-rust run linux` |

P-Rust is young. The API can still change, and apps have been tried on few real phones.

## All the pages

<div class="cols">
{%- for group in site.data.nav %}
<div><p class="group">{{ group.en }}</p><ul>
{%- for p in group.pages %}<li><a href="en/{{ p.slug }}.html">{{ p.en }}</a></li>{% endfor -%}
</ul></div>
{%- endfor %}
</div>

Finished apps with their code are in [p-rust-examples](https://github.com/Yagiz243/p-rust-examples): a shop, a social feed, a chat with its server and more.
</div>
</main>
