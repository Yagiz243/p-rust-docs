---
title: "people"
slug: components/people
description: "Several people: P-Rust `people`"
---

Shows small overlapping photos and a sentence. Each person is a photo, which may be missing, and a name.

```rust
people([(Some(photo(1)), "Awa".into()), (Some(photo(2)), "Ben".into()), (None, "Chris".into())], "with Awa and 2 others"),
```

<figure class="demo flat" data-app="components" data-page="people"><img src="../../img/components/people.webp" alt="Several people" width="390" height="52"><figcaption>The code above, running.</figcaption></figure>

| Option | What it does |
|---|---|
| `.on_click(msg)` | sends a message on tap |
