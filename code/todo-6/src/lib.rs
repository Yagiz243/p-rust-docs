use p_rust::*;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Task {
    id: u32,
    title: String,
    done: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Filter {
    All,
    Active,
    Done,
}

struct Todo {
    tasks: Vec<Task>,
    draft: String,
    next_id: u32,
    filter: Filter,
    open: Option<u32>,
    asking: bool,
}

impl Default for Todo {
    fn default() -> Self {
        Todo {
            tasks: vec![
                Task { id: 1, title: "Install Rust".into(), done: true },
                Task { id: 2, title: "Write my first app".into(), done: false },
            ],
            draft: String::new(),
            next_id: 3,
            filter: Filter::All,
            open: None,
            asking: false,
        }
    }
}

#[derive(Clone)]
enum Msg {
    Toggle(u32),
    Write(String),
    Add,
    Show(Filter),
    Open(u32),
    Rename(String),
    Back,
    AskDelete,
    KeepIt,
    Delete(u32),
}

impl App for Todo {
    type Msg = Msg;

    fn update(&mut self, msg: Msg, _ctx: &mut Ctx<Msg>) {
        match msg {
            Msg::Toggle(id) => {
                if let Some(task) = self.tasks.iter_mut().find(|task| task.id == id) {
                    task.done = !task.done;
                }
            }
            Msg::Write(text) => self.draft = text,
            Msg::Add => {
                let title = self.draft.trim().to_string();
                if !title.is_empty() {
                    self.tasks.push(Task { id: self.next_id, title, done: false });
                    self.next_id += 1;
                    self.draft.clear();
                }
            }
            Msg::Show(filter) => self.filter = filter,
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
        }
    }

    fn view(&self) -> Widget<Msg> {
        match self.tasks.iter().find(|task| Some(task.id) == self.open) {
            Some(task) => self.task_page(task),
            None => self.list_page(),
        }
    }

    fn save(&self) -> Option<String> {
        serde_json::to_string(&self.tasks).ok()
    }

    fn load(&mut self, saved: &str) {
        if let Ok(tasks) = serde_json::from_str::<Vec<Task>>(saved) {
            self.next_id = tasks.iter().map(|task| task.id + 1).max().unwrap_or(1);
            self.tasks = tasks;
        }
    }
}

impl Todo {
    fn list_page(&self) -> Widget<Msg> {
        let rows: Vec<_> = self
            .tasks
            .iter()
            .filter(|task| match self.filter {
                Filter::All => true,
                Filter::Active => !task.done,
                Filter::Done => task.done,
            })
            .map(|task| {
                item(&task.title, task.done)
                    .on_toggle(Msg::Toggle(task.id))
                    .on_click(Msg::Open(task.id))
            })
            .collect();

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
    }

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
}

export_app!(Todo);
