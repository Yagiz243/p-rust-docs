---
title: "Garder des données"
slug: data
---

Ajoute deux fonctions à `impl App`. P-Rust enregistre ce texte sur le téléphone et le rend au démarrage :

```rust
fn save(&self) -> Option<String> {
    serde_json::to_string(&self.donnees).ok()
}

fn load(&mut self, saved: &str) {
    if let Ok(donnees) = serde_json::from_str(saved) {
        self.donnees = donnees;
    }
}
```

Ces données ne sont pas chiffrées par P-Rust. N'y mets jamais de mot de passe.
