---
title: "Write the backend"
slug: backend
description: "Build the backend of your P-Rust app: a separate program that receives and returns JSON."
---

The backend is a separate program that runs on a server. It can be written in Rust, Node.js, PHP or anything else: it
only has to receive and return JSON.

[`notes`](https://github.com/Yagiz243/p-rust-examples/tree/main/notes) is a complete example, with accounts and notes.
Start the server in one terminal:

```
cargo run -p notes-server
```

and the app in another:

```
cd notes/app
p-rust run web
```

This is what the server can do. The same contract can be written in any language.

| Request | Sends | Receives |
|---|---|---|
| `POST /sign-up` | `{"name", "password"}` | `{"name", "token"}` |
| `POST /sign-in` | `{"name", "password"}` | `{"name", "token"}` |
| `POST /sign-out` | the token | nothing |
| `GET /notes` | the token | `[{"id", "text"}]` |
| `POST /notes` | the token, `{"text"}` | `{"id", "text"}` |
| `DELETE /notes/{id}` | the token | nothing |

With Rust on both sides, the app and the server share their types (`notes/types`): change a field, and the compiler
shows everything that must be updated.

**Before you put a server online:**

- use HTTPS: P-Rust Android apps refuse HTTP, except to your own computer during development
- store passwords hashed, as in the example, never in plain text
- limit the number of sign-in attempts: the example does not
- check on the server who owns each piece of data
- never put a secret key in the app, because anyone can read it in the APK
- back up the database
