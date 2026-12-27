use p_rust::*;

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
        }
    }
}

#[derive(Clone)]
enum Msg {
    Toggle(u32),
    Write(String),
    Add,
    Show(Filter),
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
        }
    }

    fn view(&self) -> Widget<Msg> {
        let rows: Vec<_> = self
            .tasks
            .iter()
            .filter(|task| match self.filter {
                Filter::All => true,
                Filter::Active => !task.done,
                Filter::Done => task.done,
            })
            .map(|task| item(&task.title, task.done).on_toggle(Msg::Toggle(task.id)))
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
}

export_app!(Todo);
