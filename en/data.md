---
title: "Keep data"
slug: data
description: "Save and restore the data of a Rust app with P-Rust."
---

Add two functions to `impl App`. P-Rust stores this text on the device and gives it back at startup:

```rust
fn save(&self) -> Option<String> {
    serde_json::to_string(&self.data).ok()
}

fn load(&mut self, saved: &str) {
    if let Ok(data) = serde_json::from_str(saved) {
        self.data = data;
    }
}
```

P-Rust does not encrypt this data. Never put a password in it.
