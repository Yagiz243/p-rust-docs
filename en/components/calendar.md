---
title: "calendar"
slug: components/calendar
description: "A month: P-Rust `calendar`"
---

The second argument is the number of empty cells before the 1st: 0 if the month starts on a Monday. A day without a message cannot be tapped.

```rust
let days = (0..31).map(|day| match day {
    day if self.picked == Some(day) => (DayLook::Selected, Some(Msg::Pick(day))),
    0..=8 => (DayLook::Past, None),
    12 | 13 => (DayLook::Closed, None),
    _ => (DayLook::Free, Some(Msg::Pick(day))),
});
let month = calendar("January 2027", 4, days).arrows(None, Some(Msg::Save));
```

<figure class="demo flat" data-app="components" data-page="calendar"><img src="../../img/components/calendar.webp" alt="A month" width="390" height="353"><figcaption>The code above, running.</figcaption></figure>

| Option | What it does |
|---|---|
| `.arrows(previous, next)` | messages of the arrows, or `None` |
