---
title: "Use the phone"
slug: phone
description: "Use the features of the phone from a Rust app with P-Rust."
---

In `update`, `ctx` gives access to the phone:

```rust
Msg::Take => ctx.take_photo(Msg::Photo),
Msg::Photo(Ok(photo)) => self.photo = Some(photo),
Msg::Photo(Err(e)) => self.error = Some(format!("{e:?}")),
Msg::Remind => ctx.notify(
    Notification::new(1, "Reminder", "It's time!").after_seconds(3600),
    Msg::Reminded,
),
```

| You want | Code |
|---|---|
| Take or pick a photo | `ctx.take_photo(Msg::Photo)`, `ctx.pick_photo(Msg::Photo)` |
| Show a photo | `photo(&p).height(200)` in `view` |
| Send a photo to the server | `Request::post(url).photo(&p)` |
| Record a voice message | `ctx.record(Msg::Started)`, then `ctx.stop_recording(Msg::Voice)` or `ctx.cancel_recording()` |
| Pick a video | `ctx.pick_video(Msg::Video)` |
| Pick a document | `ctx.pick_file(Msg::Document)`: its name is in `media.name` |
| Send a voice message, a video or a document | `Request::post(url).media(&m)` |
| Send the file inside a form | `Request::post(url).media(&m).form("file")` |
| Show a sound, a video or a photo from the Internet | `audio(url, seconds)`, `video(url)`, `photo_at(url)` in `view` |
| Show a map | `map(latitude, longitude)` in `view` |
| Notification, now or later | `ctx.notify(notification, Msg::Done)` |
| Location | `ctx.locate(Msg::Position)` |
| Call, SMS, email | `ctx.call(number)`, `ctx.sms(number, text)`, `ctx.email(address, subject, text)` |
| Share, copy, open a website | `ctx.share(text)`, `ctx.copy(text)`, `ctx.open(url)` |
| Vibrate | `ctx.vibrate()` |

Notifications, location and the microphone need the user's permission. Declare them in
`Cargo.toml`:

```toml
[package.metadata.p-rust]
permissions = ["notifications", "location", "microphone"]
```

The user can refuse: always handle the `Err` case. Photos need no permission.

Good to know:

- Calls and SMS are only prepared: the user presses the button to call or send.
- On Android, a scheduled notification is lost if the phone restarts.
- Notifications sent by a server work on the web, with `ctx.subscribe_push`: see the `chat` example. They are not
  available yet in the Android, iPhone and desktop apps.
- Some features are limited in the browser. On iPhone, web notifications require adding the page to the Home Screen.

`p-rust new demo --template phone` creates an app that shows all these features.
