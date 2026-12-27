---
title: "date_field, time_field"
slug: components/date_field
description: "A date or a time: P-Rust `date_field`"
---

Opens the calendar or the clock of the phone. A date is written `2026-12-25`, a time `14:30`. An empty text means nothing is chosen.

```rust
date_field("Departure day", &self.day).on_input(Msg::Day),
time_field("Departure time", &self.time).on_input(Msg::Time),
```

<figure class="demo flat" data-app="components" data-page="date_field"><img src="../../img/components/date_field.webp" alt="A date or a time" width="390" height="208"><figcaption>The code above, running.</figcaption></figure>

| Option | What it does |
|---|---|
| `.on_input(Msg::Day)` | receives the date or the time |
| `.placeholder("When?")` | text shown before any choice |
