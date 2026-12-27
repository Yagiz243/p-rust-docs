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
enum Msg {
    Toggle(u32),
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
        }
    }

    fn view(&self) -> Widget<Msg> {
        let rows: Vec<_> = self
            .tasks
            .iter()
            .map(|task| item(&task.title, task.done).on_toggle(Msg::Toggle(task.id)))
            .collect();

        screen("To do", [list(rows)])
    }
}

export_app!(Todo);
