---
title: "calendar"
slug: components/calendar
description: "Un mois: P-Rust `calendar`"
---

Le deuxième argument est le nombre de cases vides avant le 1er : 0 si le mois commence un lundi. Un jour sans message ne se touche pas.

```rust
let days = (0..31).map(|day| match day {
    day if self.picked == Some(day) => (DayLook::Selected, Some(Msg::Pick(day))),
    0..=8 => (DayLook::Past, None),
    12 | 13 => (DayLook::Closed, None),
    _ => (DayLook::Free, Some(Msg::Pick(day))),
});
let month = calendar("January 2027", 4, days).arrows(None, Some(Msg::Save));
```

<figure class="demo flat" data-app="components" data-page="calendar"><img src="../../img/components/calendar.webp" alt="Un mois" width="390" height="353"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>

| Option | Ce que ça fait |
|---|---|
| `.arrows(previous, next)` | messages des flèches, ou `None` |
