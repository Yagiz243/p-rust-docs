---
title: "time"
slug: components/time
description: "A date or a time: P-Rust `time`"
---

Takes seconds since 1970 and writes them in the time zone of the phone. `now()` gives the current time.

```rust
time(now() - 60),
time(now() - 3 * 86400),
```

<figure class="demo flat" data-app="components" data-page="time"><img src="../../img/components/time.webp" alt="A date or a time" width="390" height="83"><figcaption>The code above, running.</figcaption></figure>
