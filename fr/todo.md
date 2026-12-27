---
title: "Tutoriel : une liste de tâches"
slug: todo
description: "Construis une vraie liste de tâches en Rust, étape par étape, et mets-la sur ton téléphone."
---

Tu vas construire une vraie application : ajouter des tâches, les cocher, les filtrer, les renommer, les supprimer, et les retrouver demain. Tout tient dans un seul fichier, `src/lib.rs`. Le code est en anglais, comme dans la plupart des projets.

Il te faut [Rust et l'outil P-Rust](start.html). Si tu n'as jamais écrit de Rust, lis d'abord [Tu ne connais pas Rust ?](rust.html)

Voici le résultat. Touche le bouton et utilise-le :

<figure class="demo" data-app="todo-7"><img src="../img/todo-7.webp" alt="La liste de tâches" width="390" height="660" loading="lazy"><figcaption>L'application terminée, écrite en Rust.</figcaption></figure>

## 1. Afficher une liste

Crée le projet :

```
p-rust new todo
cd todo
```

Ouvre `src/lib.rs`, efface tout, et colle ceci :

```rust
use p_rust::*;

struct Task {
    id: u32,
    title: String,
    done: bool,
}

struct Todo {
    tasks: Vec<Task>,
}

impl Default for Todo {
    fn default() -> Self {
        Todo {
            tasks: vec![
                Task { id: 1, title: "Install Rust".into(), done: true },
                Task { id: 2, title: "Write my first app".into(), done: false },
            ],
        }
    }
}

#[derive(Clone)]
enum Msg {}

impl App for Todo {
    type Msg = Msg;

    fn update(&mut self, msg: Msg, _ctx: &mut Ctx<Msg>) {
        match msg {}
    }

    fn view(&self) -> Widget<Msg> {
        let rows: Vec<_> = self
            .tasks
            .iter()
            .map(|task| item(&task.title, task.done))
            .collect();

        screen("To do", [list(rows)])
    }
}

export_app!(Todo);
```

De haut en bas :

- `Task` est une tâche. `Todo` est l'état de l'application, tout ce qu'elle retient.
- `Default` donne l'état au premier lancement, avec deux tâches d'exemple.
- `Msg` contiendra ce que l'utilisateur peut faire. Rien pour l'instant.
- `view` transforme l'état en écran : un `item` par tâche, dans une `list`.

Lance-la, puis ouvre l'adresse affichée dans le terminal :

```
p-rust run web
```

<figure class="demo" data-app="todo-1"><img src="../img/todo-1.webp" alt="La liste de tâches" width="390" height="660" loading="lazy"><figcaption>L'étape 1 en marche.</figcaption></figure>

Rust prévient que `id` n'est jamais lu. C'est normal, l'étape suivante s'en sert.

Après chaque changement, arrête la commande avec Ctrl+C et relance-la.

## 2. Cocher une tâche

Toucher l'écran envoie un message. Ajoute le premier dans `Msg` :

```rust
#[derive(Clone)]
enum Msg {
    Toggle(u32),
}
```

`Toggle(u32)` transporte l'`id` de la tâche. Dis maintenant ce qu'il fait, dans `update` :

```rust
fn update(&mut self, msg: Msg, _ctx: &mut Ctx<Msg>) {
    match msg {
        Msg::Toggle(id) => {
            if let Some(task) = self.tasks.iter_mut().find(|task| task.id == id) {
                task.done = !task.done;
            }
        }
    }
}
```

Enfin, envoie ce message quand on coche une ligne. Dans `view`, remplace la ligne `.map` :

```rust
.map(|task| item(&task.title, task.done).on_toggle(Msg::Toggle(task.id)))
```

Toutes les applications P-Rust marchent ainsi : toucher envoie un message, `update` change l'état, et `view` redessine l'écran. Tu ne modifies jamais l'écran toi-même.

<figure class="demo" data-app="todo-2"><img src="../img/todo-2.webp" alt="La liste de tâches" width="390" height="660" loading="lazy"><figcaption>L'étape 2 en marche.</figcaption></figure>

[Voir le fichier complet de cette étape](https://github.com/Yagiz243/p-rust-docs/blob/main/code/todo-2/src/lib.rs)

## 3. Ajouter une tâche

L'application doit retenir le texte en train d'être écrit, et donner un numéro à chaque tâche. Ajoute deux champs à `Todo` :

```rust
struct Todo {
    tasks: Vec<Task>,
    draft: String,
    next_id: u32,
}
```

Donne-leur une valeur dans `default`, après `tasks` :

```rust
draft: String::new(),
next_id: 3,
```

Ajoute deux messages :

```rust
Write(String),
Add,
```

Traite-les dans `update` :

```rust
Msg::Write(text) => self.draft = text,
Msg::Add => {
    let title = self.draft.trim().to_string();
    if !title.is_empty() {
        self.tasks.push(Task { id: self.next_id, title, done: false });
        self.next_id += 1;
        self.draft.clear();
    }
}
```

Un titre vide est ignoré, et le champ se vide après chaque ajout. Mets maintenant un champ de texte et un bouton à l'écran :

```rust
screen("To do", [
    text_field("New task", &self.draft)
        .on_input(Msg::Write)
        .on_submit(Msg::Add),
    button("Add").primary().on_click(Msg::Add),
    list(rows),
])
```

`on_input` envoie le texte à chaque lettre. `on_submit` envoie `Add` quand on appuie sur Entrée au clavier.

<figure class="demo" data-app="todo-3"><img src="../img/todo-3.webp" alt="La liste de tâches" width="390" height="660" loading="lazy"><figcaption>L'étape 3 en marche.</figcaption></figure>

[Voir le fichier complet de cette étape](https://github.com/Yagiz243/p-rust-docs/blob/main/code/todo-3/src/lib.rs)

## 4. Filtrer la liste

Écris d'abord les filtres possibles, au-dessus de `Todo` :

```rust
#[derive(Clone, Copy, PartialEq)]
enum Filter {
    All,
    Active,
    Done,
}
```

Ajoute `filter: Filter` à `Todo`, `filter: Filter::All` à `default`, et `Show(Filter)` à `Msg`. Puis, dans `update` :

```rust
Msg::Show(filter) => self.filter = filter,
```

Dans `view`, garde seulement les tâches qui correspondent. Ceci va entre `.iter()` et `.map(..)` :

```rust
.filter(|task| match self.filter {
    Filter::All => true,
    Filter::Active => !task.done,
    Filter::Done => task.done,
})
```

Remplace ensuite le `screen` par ceci :

```rust
let left = self.tasks.iter().filter(|task| !task.done).count();
let summary = match left {
    0 => "Nothing left to do".to_string(),
    1 => "1 task left".to_string(),
    n => format!("{n} tasks left"),
};

let filters = [("All", Filter::All), ("Active", Filter::Active), ("Done", Filter::Done)]
    .map(|(name, filter)| chip(name, self.filter == filter, Msg::Show(filter)));

let tasks = if rows.is_empty() {
    text("No task here.").style(Style::Caption)
} else {
    list(rows)
};

screen("To do", [
    text_field("New task", &self.draft)
        .on_input(Msg::Write)
        .on_submit(Msg::Add),
    button("Add").primary().on_click(Msg::Add),
    chips(filters),
    tasks,
])
.subtitle(summary)
```

Trois nouveautés : `chips` montre une rangée de choix, `subtitle` ajoute une ligne sous le titre, et une liste sans tâche affiche une phrase au lieu d'un vide.

<figure class="demo" data-app="todo-4"><img src="../img/todo-4.webp" alt="La liste de tâches" width="390" height="660" loading="lazy"><figcaption>L'étape 4 en marche.</figcaption></figure>

[Voir le fichier complet de cette étape](https://github.com/Yagiz243/p-rust-docs/blob/main/code/todo-4/src/lib.rs)

## 5. Ouvrir, renommer et supprimer

Pas besoin d'outil spécial pour avoir plusieurs pages. L'état dit quelle page est ouverte, et `view` dessine celle-là.

Ajoute `open: Option<u32>` et `asking: bool` à `Todo`, avec `open: None` et `asking: false` dans `default`. Puis ces messages :

```rust
Open(u32),
Rename(String),
Back,
AskDelete,
KeepIt,
Delete(u32),
```

Et ce qu'ils font :

```rust
Msg::Open(id) => self.open = Some(id),
Msg::Rename(title) => {
    if let Some(task) = self.tasks.iter_mut().find(|task| Some(task.id) == self.open) {
        task.title = title;
    }
}
Msg::Back => self.open = None,
Msg::AskDelete => self.asking = true,
Msg::KeepIt => self.asking = false,
Msg::Delete(id) => {
    self.tasks.retain(|task| task.id != id);
    self.asking = false;
    self.open = None;
}
```

Une ligne peut maintenant être cochée ou ouverte :

```rust
.map(|task| {
    item(&task.title, task.done)
        .on_toggle(Msg::Toggle(task.id))
        .on_click(Msg::Open(task.id))
})
```

`view` choisit la page :

```rust
fn view(&self) -> Widget<Msg> {
    match self.tasks.iter().find(|task| Some(task.id) == self.open) {
        Some(task) => self.task_page(task),
        None => self.list_page(),
    }
}
```

Déplace l'ancien contenu de `view` dans une fonction `list_page`, dans un bloc `impl Todo { .. }` à part. À côté, écris la page d'une tâche :

```rust
fn task_page(&self, task: &Task) -> Widget<Msg> {
    let page = screen("Task", [
        text_field("Title", &task.title).on_input(Msg::Rename),
        button(if task.done { "Mark as not done" } else { "Mark as done" })
            .primary()
            .on_click(Msg::Toggle(task.id)),
        button("Delete").on_click(Msg::AskDelete),
    ])
    .on_back(Msg::Back);

    if self.asking {
        page.dialog(dialog(
            "Delete this task?",
            "You cannot undo this.",
            ("Delete", Msg::Delete(task.id)),
            ("Keep it", Msg::KeepIt),
        ))
    } else {
        page
    }
}
```

`on_back` montre la flèche de retour, et répond aussi au geste retour du téléphone. `dialog` pose la question avant de supprimer, car on ne peut pas revenir en arrière.

<figure class="demo" data-app="todo-5"><img src="../img/todo-5.webp" alt="La liste de tâches" width="390" height="660" loading="lazy"><figcaption>L'étape 5 en marche.</figcaption></figure>

[Voir le fichier complet de cette étape](https://github.com/Yagiz243/p-rust-docs/blob/main/code/todo-5/src/lib.rs)

## 6. Garder les tâches

Si tu fermes l'application maintenant, les tâches sont perdues. Deux fonctions suffisent. Ajoute cette ligne en haut du fichier :

```rust
use serde::{Deserialize, Serialize};
```

Mets `#[derive(Serialize, Deserialize)]` au-dessus de `struct Task`. Puis, dans `impl App for Todo`, après `view` :

```rust
fn save(&self) -> Option<String> {
    serde_json::to_string(&self.tasks).ok()
}

fn load(&mut self, saved: &str) {
    if let Ok(tasks) = serde_json::from_str::<Vec<Task>>(saved) {
        self.next_id = tasks.iter().map(|task| task.id + 1).max().unwrap_or(1);
        self.tasks = tasks;
    }
}
```

P-Rust appelle `save` après chaque message et `load` au démarrage. Si le texte enregistré est illisible, l'application garde son premier état et ne plante pas.

Pour vérifier, ajoute une tâche, recharge la page, et regarde : elle est toujours là.

<figure class="demo" data-app="todo-6"><img src="../img/todo-6.webp" alt="La liste de tâches" width="390" height="660" loading="lazy"><figcaption>L'étape 6 en marche.</figcaption></figure>

[Voir le fichier complet de cette étape](https://github.com/Yagiz243/p-rust-docs/blob/main/code/todo-6/src/lib.rs)

## 7. Choisir les couleurs

`theme` donne les couleurs en mode clair et sombre, `look` donne les formes. Ajoute-les à `impl App for Todo` :

```rust
fn theme(&self) -> Theme {
    Theme {
        light: Palette {
            background: Color(0xeaf4ee),
            surface: Color(0xffffff),
            text: Color(0x10261b),
            accent: Color(0x176b43),
            on_accent: Color(0xffffff),
        },
        dark: Palette {
            background: Color(0x0c1711),
            surface: Color(0x15241b),
            text: Color(0xeef7f1),
            accent: Color(0x7fd6a4),
            on_accent: Color(0x0b2516),
        },
        radius: 16,
        font: Font::Sans,
    }
}
```

```rust
fn look(&self) -> Look {
    Look { pill: true, ..Default::default() }
}
```

Change `accent`, et toute l'application suit. L'application en haut de cette page est celle-ci.

[Voir le fichier terminé](https://github.com/Yagiz243/p-rust-docs/blob/main/code/todo-7/src/lib.rs)

## 8. La tester

L'état et les messages sont du Rust ordinaire : on peut tester l'application sans écran. À la fin du fichier :

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_ticks_and_deletes() {
        let mut app = Todo::default();
        let mut ctx = Ctx::default();

        app.update(Msg::Write("Buy bread".into()), &mut ctx);
        app.update(Msg::Add, &mut ctx);
        assert_eq!(app.tasks[2].title, "Buy bread");

        app.update(Msg::Toggle(3), &mut ctx);
        assert!(app.tasks[2].done);

        app.update(Msg::Delete(3), &mut ctx);
        assert_eq!(app.tasks.len(), 2);
    }
}
```

```
cargo test
```

## 9. La mettre sur ton téléphone

Branche un téléphone Android avec le débogage USB activé, ou lance un émulateur :

```
p-rust run android
```

Sur un Mac, `p-rust run ios` l'ouvre dans le simulateur d'iPhone. Le code ne change pas.

Avant de la partager, ouvre `Cargo.toml` et règle le nom, l'identifiant et la couleur de l'icône. Puis `p-rust build android` fabrique le fichier à envoyer. La page [Android et Play Store](android.html) explique la suite.

## Aller plus loin

Essaie tout seul :

- une date limite, avec `date_field("Pour le", &task.due)`
- une note sur chaque tâche, avec `text_field("Note", &task.note).multiline()`
- un rappel, avec `ctx.notify`, expliqué dans [Utiliser le téléphone](phone.html)
