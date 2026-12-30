---
title: "New to Rust?"
slug: rust
description: "New to Rust? The little you need to know to start building an app with P-Rust."
---

A P-Rust app is written in Rust, and there is no way around it yet. But you need little of it to start.

**1. Start from a template.** Create an app with `--template shop`, then change the texts, prices and colours in
`src/lib.rs`. Run `p-rust run web` again after each change.

**2. Get help from an AI.** Every new project contains `AGENTS.md`, a summary of P-Rust made for assistants. Give it this
file and your `src/lib.rs`, then ask, for example: "Add a Contacts page to the bottom bar." Read the result, then run
`cargo test` and `p-rust run web`.

**3. Learn what you need.** For a P-Rust app, this is enough at first:

- text and numbers: `String`, `i32`, `bool`
- groups of data: `struct` and `Vec`
- choices: `enum`, `match` and `if`
- missing values: `Option`

The hard parts of Rust, such as lifetimes and threads, are almost never needed here. In
[the Rust book](https://doc.rust-lang.org/book/), chapters 1 to 6 and 8 cover this list.
