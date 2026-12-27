---
title: "date_field, time_field"
slug: components/date_field
description: "Une date ou une heure à choisir: P-Rust `date_field`"
---

Ouvre le calendrier ou l'horloge du téléphone. Une date s'écrit `2026-12-25`, une heure `14:30`. Un texte vide veut dire que rien n'est choisi.

```rust
date_field("Departure day", &self.day).on_input(Msg::Day),
time_field("Departure time", &self.time).on_input(Msg::Time),
```

<figure class="demo flat" data-app="components" data-page="date_field"><img src="../../img/components/date_field.webp" alt="Une date ou une heure à choisir" width="390" height="208"><figcaption>Le code ci-dessus, en marche.</figcaption></figure>

| Option | Ce que ça fait |
|---|---|
| `.on_input(Msg::Day)` | reçoit la date ou l'heure |
| `.placeholder("When?")` | texte montré avant le choix |
