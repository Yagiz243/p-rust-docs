use p_rust::*;

struct Task {
    id: u32,
    title: String,
    done: bool,
}

struct Todo {
    tasks: Vec<Task>,
    draft: String,
    next_id: u32,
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
        }
    }
}

#[derive(Clone)]
enum Msg {
    Toggle(u32),
    Write(String),
    Add,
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
        }
    }

    fn view(&self) -> Widget<Msg> {
        let rows: Vec<_> = self
            .tasks
            .iter()
            .map(|task| item(&task.title, task.done).on_toggle(Msg::Toggle(task.id)))
            .collect();

        screen("To do", [
            text_field("New task", &self.draft)
                .on_input(Msg::Write)
                .on_submit(Msg::Add),
            button("Add").primary().on_click(Msg::Add),
            list(rows),
        ])
    }
}

export_app!(Todo);
