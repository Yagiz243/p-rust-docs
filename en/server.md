---
title: "Talk to a server"
slug: server
description: "Send HTTP requests from a Rust app with P-Rust and handle the answers and errors."
---

```rust
use p_rust::http::{Error, Request};

// In update:
Msg::Load => {
    ctx.send(Request::get("https://example.com/notes"), |response| Msg::Notes(response.json()));
}
Msg::Notes(Ok(notes)) => self.notes = notes,
Msg::Notes(Err(Error::Unreachable)) => self.error = Some("No connection.".into()),
Msg::Notes(Err(_)) => self.error = Some("The server had a problem.".into()),
```

`send` does not wait: the app stays responsive, and the answer comes back later as a message. There are also `post`,
`put` and `delete`, with `.json(&value)` to send data and `.bearer(&token)` to prove who is signed in.

## In real time

A normal request asks a question and waits for the answer. To let the server speak whenever it wants, as in a chat, keep
a connection open:

```rust
use p_rust::live::Event;

fn start(&mut self, ctx: &mut Ctx<Msg>) {
    ctx.connect("live", "wss://example.com/live", Msg::Live);
}

// In update:
Msg::Live(Event::Open) => ctx.emit("live", &hello),
Msg::Live(Event::Message(text)) => { /* a message from the server */ }
Msg::Live(Event::Closed) => ctx.after(3000, Msg::Reconnect),
```

The connection stops when the app is closed, and the phone may cut it in the background: when the app comes back,
reconnect and reload what has changed. The
[`chat`](https://github.com/Yagiz243/p-rust-examples/tree/main/chat) example shows all this, with its server. To try it,
from the `p-rust-examples` folder:

```
cargo run -p chat-server
```

then, in another terminal, `cd chat/app` and `p-rust run web`. Open the page in two different browsers to talk between
two people.
