---
title: "Tutorial: a to-do list"
slug: todo
description: "Build a complete to-do list app in Rust, step by step, and run it on your phone."
---

You will build a real app: add tasks, tick them off, filter, rename and delete them, and find them again tomorrow. Everything fits in one file, `src/lib.rs`.

You need [Rust and the P-Rust tool](start.html). If you have never written Rust, read [New to Rust?](rust.html) first.

This is where you are going. Touch the button and use it:

<figure class="demo" data-app="todo-7"><img src="../img/todo-7.webp" alt="The to-do app" width="390" height="660" loading="lazy"><figcaption>The finished app, written in Rust.</figcaption></figure>

## 1. Show a list

Create the project:

```
p-rust new todo
cd todo
```

Open `src/lib.rs`, delete everything, and paste this:

```rust
use p_rust::*;

struct Task {
    id: u32,
    title: String,
    done: bool,
}

struct Todo {
    tasks: Vec<Task>,
}

impl Default for Todo {
    fn default() -> Self {
        Todo {
            tasks: vec![
                Task { id: 1, title: "Install Rust".into(), done: true },
                Task { id: 2, title: "Write my first app".into(), done: false },
            ],
        }
    }
}

#[derive(Clone)]
enum Msg {}

impl App for Todo {
    type Msg = Msg;

    fn update(&mut self, msg: Msg, _ctx: &mut Ctx<Msg>) {
        match msg {}
    }

    fn view(&self) -> Widget<Msg> {
        let rows: Vec<_> = self
            .tasks
            .iter()
            .map(|task| item(&task.title, task.done))
            .collect();

        screen("To do", [list(rows)])
    }
}

export_app!(Todo);
```

Read it from top to bottom:

- `Task` is one task. `Todo` is the state of the app, everything it remembers.
- `Default` gives the state at first launch, with two tasks as an example.
- `Msg` will hold what the user can do. Nothing yet.
- `view` turns the state into a screen: one `item` per task, inside a `list`.

Run it, then open the address shown in the terminal:

```
p-rust run web
```

<figure class="demo" data-app="todo-1"><img src="../img/todo-1.webp" alt="The to-do app" width="390" height="660" loading="lazy"><figcaption>Step 1 running.</figcaption></figure>

Rust warns that `id` is never read. That is normal, the next step uses it.

After each change, stop the command with Ctrl+C and run it again.

## 2. Tick a task

A touch sends a message. Add the first one to `Msg`:

```rust
#[derive(Clone)]
enum Msg {
    Toggle(u32),
}
```

`Toggle(u32)` carries the `id` of the task. Now say what it does, in `update`:

```rust
fn update(&mut self, msg: Msg, _ctx: &mut Ctx<Msg>) {
    match msg {
        Msg::Toggle(id) => {
            if let Some(task) = self.tasks.iter_mut().find(|task| task.id == id) {
                task.done = !task.done;
            }
        }
    }
}
```

Last, send this message when an item is ticked. In `view`, replace the `.map` line:

```rust
.map(|task| item(&task.title, task.done).on_toggle(Msg::Toggle(task.id)))
```

This is the loop of every P-Rust app: a touch sends a message, `update` changes the state, and `view` draws the screen again. You never change the screen yourself.

<figure class="demo" data-app="todo-2"><img src="../img/todo-2.webp" alt="The to-do app" width="390" height="660" loading="lazy"><figcaption>Step 2 running.</figcaption></figure>

[See the complete file for this step](https://github.com/Yagiz243/p-rust-docs/blob/main/code/todo-2/src/lib.rs)

## 3. Add a task

The app must remember the text being typed, and give each task its own number. Add two fields to `Todo`:

```rust
struct Todo {
    tasks: Vec<Task>,
    draft: String,
    next_id: u32,
}
```

Give them a value in `default`, after `tasks`:

```rust
draft: String::new(),
next_id: 3,
```

Add two messages:

```rust
Write(String),
Add,
```

Handle them in `update`:

```rust
Msg::Write(text) => self.draft = text,
Msg::Add => {
    let title = self.draft.trim().to_string();
    if !title.is_empty() {
        self.tasks.push(Task { id: self.next_id, title, done: false });
        self.next_id += 1;
        self.draft.clear();
    }
}
```

An empty title is ignored, and the field is cleared after each task. Now put a text field and a button on the screen:

```rust
screen("To do", [
    text_field("New task", &self.draft)
        .on_input(Msg::Write)
        .on_submit(Msg::Add),
    button("Add").primary().on_click(Msg::Add),
    list(rows),
])
```

`on_input` sends the text at each letter. `on_submit` sends `Add` when the user presses Enter on the keyboard.

<figure class="demo" data-app="todo-3"><img src="../img/todo-3.webp" alt="The to-do app" width="390" height="660" loading="lazy"><figcaption>Step 3 running.</figcaption></figure>

[See the complete file for this step](https://github.com/Yagiz243/p-rust-docs/blob/main/code/todo-3/src/lib.rs)

## 4. Filter the list

First, list the possible filters. Put this above `Todo`:

```rust
#[derive(Clone, Copy, PartialEq)]
enum Filter {
    All,
    Active,
    Done,
}
```

Add `filter: Filter` to `Todo`, `filter: Filter::All` to `default`, and `Show(Filter)` to `Msg`. Then, in `update`:

```rust
Msg::Show(filter) => self.filter = filter,
```

In `view`, keep only the matching tasks. This goes between `.iter()` and `.map(..)`:

```rust
.filter(|task| match self.filter {
    Filter::All => true,
    Filter::Active => !task.done,
    Filter::Done => task.done,
})
```

Then replace the `screen` with this:

```rust
let left = self.tasks.iter().filter(|task| !task.done).count();
let summary = match left {
    0 => "Nothing left to do".to_string(),
    1 => "1 task left".to_string(),
    n => format!("{n} tasks left"),
};

let filters = [("All", Filter::All), ("Active", Filter::Active), ("Done", Filter::Done)]
    .map(|(name, filter)| chip(name, self.filter == filter, Msg::Show(filter)));

let tasks = if rows.is_empty() {
    text("No task here.").style(Style::Caption)
} else {
    list(rows)
};

screen("To do", [
    text_field("New task", &self.draft)
        .on_input(Msg::Write)
        .on_submit(Msg::Add),
    button("Add").primary().on_click(Msg::Add),
    chips(filters),
    tasks,
])
.subtitle(summary)
```

Three new things here: `chips` shows a row of choices, `subtitle` puts a line under the title, and a list with no task shows a sentence instead of an empty space.

<figure class="demo" data-app="todo-4"><img src="../img/todo-4.webp" alt="The to-do app" width="390" height="660" loading="lazy"><figcaption>Step 4 running.</figcaption></figure>

[See the complete file for this step](https://github.com/Yagiz243/p-rust-docs/blob/main/code/todo-4/src/lib.rs)

## 5. Open, rename and delete

An app with several pages needs no special tool. The state says which page is open, and `view` draws that one.

Add `open: Option<u32>` and `asking: bool` to `Todo`, with `open: None` and `asking: false` in `default`. Then add these messages:

```rust
Open(u32),
Rename(String),
Back,
AskDelete,
KeepIt,
Delete(u32),
```

And what they do:

```rust
Msg::Open(id) => self.open = Some(id),
Msg::Rename(title) => {
    if let Some(task) = self.tasks.iter_mut().find(|task| Some(task.id) == self.open) {
        task.title = title;
    }
}
Msg::Back => self.open = None,
Msg::AskDelete => self.asking = true,
Msg::KeepIt => self.asking = false,
Msg::Delete(id) => {
    self.tasks.retain(|task| task.id != id);
    self.asking = false;
    self.open = None;
}
```

An item can now be ticked or opened:

```rust
.map(|task| {
    item(&task.title, task.done)
        .on_toggle(Msg::Toggle(task.id))
        .on_click(Msg::Open(task.id))
})
```

`view` chooses the page:

```rust
fn view(&self) -> Widget<Msg> {
    match self.tasks.iter().find(|task| Some(task.id) == self.open) {
        Some(task) => self.task_page(task),
        None => self.list_page(),
    }
}
```

Move the old content of `view` to a function named `list_page`, in a separate `impl Todo { .. }` block. Next to it, write the page of a task:

```rust
fn task_page(&self, task: &Task) -> Widget<Msg> {
    let page = screen("Task", [
        text_field("Title", &task.title).on_input(Msg::Rename),
        button(if task.done { "Mark as not done" } else { "Mark as done" })
            .primary()
            .on_click(Msg::Toggle(task.id)),
        button("Delete").on_click(Msg::AskDelete),
    ])
    .on_back(Msg::Back);

    if self.asking {
        page.dialog(dialog(
            "Delete this task?",
            "You cannot undo this.",
            ("Delete", Msg::Delete(task.id)),
            ("Keep it", Msg::KeepIt),
        ))
    } else {
        page
    }
}
```

`on_back` shows the back arrow, and also answers the back gesture of the phone. `dialog` asks before deleting, because it cannot be undone.

<figure class="demo" data-app="todo-5"><img src="../img/todo-5.webp" alt="The to-do app" width="390" height="660" loading="lazy"><figcaption>Step 5 running.</figcaption></figure>

[See the complete file for this step](https://github.com/Yagiz243/p-rust-docs/blob/main/code/todo-5/src/lib.rs)

## 6. Keep the tasks

Close the app now, and the tasks are lost. Two functions fix that. Add this line at the top of the file:

```rust
use serde::{Deserialize, Serialize};
```

Put `#[derive(Serialize, Deserialize)]` above `struct Task`. Then, in `impl App for Todo`, after `view`:

```rust
fn save(&self) -> Option<String> {
    serde_json::to_string(&self.tasks).ok()
}

fn load(&mut self, saved: &str) {
    if let Ok(tasks) = serde_json::from_str::<Vec<Task>>(saved) {
        self.next_id = tasks.iter().map(|task| task.id + 1).max().unwrap_or(1);
        self.tasks = tasks;
    }
}
```

P-Rust calls `save` after each message and `load` at startup. If the saved text cannot be read, the app keeps its first state and does not crash.

To check, add a task, reload the page, and look: it is still there.

<figure class="demo" data-app="todo-6"><img src="../img/todo-6.webp" alt="The to-do app" width="390" height="660" loading="lazy"><figcaption>Step 6 running.</figcaption></figure>

[See the complete file for this step](https://github.com/Yagiz243/p-rust-docs/blob/main/code/todo-6/src/lib.rs)

## 7. Choose the colours

`theme` gives the colours for light and dark mode, `look` gives the shapes. Add them to `impl App for Todo`:

```rust
fn theme(&self) -> Theme {
    Theme {
        light: Palette {
            background: Color(0xeaf4ee),
            surface: Color(0xffffff),
            text: Color(0x10261b),
            accent: Color(0x176b43),
            on_accent: Color(0xffffff),
        },
        dark: Palette {
            background: Color(0x0c1711),
            surface: Color(0x15241b),
            text: Color(0xeef7f1),
            accent: Color(0x7fd6a4),
            on_accent: Color(0x0b2516),
        },
        radius: 16,
        font: Font::Sans,
    }
}
```

```rust
fn look(&self) -> Look {
    Look { pill: true, ..Default::default() }
}
```

Change `accent` and see the whole app follow. The app at the top of this page is this one.

[See the finished file](https://github.com/Yagiz243/p-rust-docs/blob/main/code/todo-7/src/lib.rs)

## 8. Test it

The state and the messages are plain Rust, so you can test the app without a screen. At the end of the file:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_ticks_and_deletes() {
        let mut app = Todo::default();
        let mut ctx = Ctx::default();

        app.update(Msg::Write("Buy bread".into()), &mut ctx);
        app.update(Msg::Add, &mut ctx);
        assert_eq!(app.tasks[2].title, "Buy bread");

        app.update(Msg::Toggle(3), &mut ctx);
        assert!(app.tasks[2].done);

        app.update(Msg::Delete(3), &mut ctx);
        assert_eq!(app.tasks.len(), 2);
    }
}
```

```
cargo test
```

## 9. Put it on your phone

Connect an Android phone with USB debugging turned on, or start an emulator:

```
p-rust run android
```

On a Mac, `p-rust run ios` opens it in the iPhone simulator. The code does not change.

Before sharing it, open `Cargo.toml` and set the name, the identifier and the icon colour. Then `p-rust build android` makes the file to send. The page [Android and Google Play](android.html) explains the rest.

## Go further

Try these on your own:

- a due date, with `date_field("Due", &task.due)`
- a note on each task, with `text_field("Note", &task.note).multiline()`
- a reminder, with `ctx.notify`, explained in [Use the phone](phone.html)
