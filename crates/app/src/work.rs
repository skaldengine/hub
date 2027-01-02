use skald_hub_core::{Answer, Command, Fail, Hub, Job, editor::Editor, run};
use std::sync::{
    Arc,
    mpsc::{Receiver, Sender, TryRecvError, channel},
};

pub struct Task {
    pub command: Command,
    pub then: Option<Command>,
    pub job: Arc<Job>,
    answer: Receiver<Result<Answer, Fail>>,
}

pub struct Done {
    pub command: Command,
    pub then: Option<Command>,
    pub answer: Result<Answer, Fail>,
}

pub struct Work {
    tasks: Vec<Task>,
    late: (Sender<Option<Fail>>, Receiver<Option<Fail>>),
}

impl Default for Work {
    fn default() -> Self {
        Self { tasks: vec![], late: channel() }
    }
}

impl Work {
    pub fn start(&mut self, ctx: &egui::Context, hub: &Arc<Hub>, command: Command, then: Option<Command>) {
        if self.tasks.iter().any(|t| t.command == command) {
            return;
        }
        let (send, answer) = channel();
        let job = Arc::new(Job::default());
        let (hub, ctx) = (hub.clone(), ctx.clone());
        let (own_job, own_command) = (job.clone(), command.clone());
        let late = self.late.0.clone();
        std::thread::spawn(move || {
            send.send(run(&hub, &own_command, &own_job)).ok();
            ctx.request_repaint();
            if let Some(editor) = own_job.kept() {
                late.send(Editor::watch(editor)).ok();
                ctx.request_repaint();
            }
        });
        self.tasks.push(Task { command, then, job, answer });
    }
    pub fn done(&mut self) -> Vec<Done> {
        let mut all = vec![];
        self.tasks.retain(|t| {
            let answer = match t.answer.try_recv() {
                Ok(answer) => answer,
                Err(TryRecvError::Empty) => return true,
                Err(TryRecvError::Disconnected) => Err(Fail::new("bad_answer").with("detail", "–")),
            };
            all.push(Done { command: t.command.clone(), then: t.then.clone(), answer });
            false
        });
        all
    }
    pub fn late(&self) -> Vec<Option<Fail>> {
        self.late.1.try_iter().collect()
    }
    pub fn find(&self, is: impl Fn(&Command) -> bool) -> Option<&Task> {
        self.tasks.iter().find(|t| is(&t.command))
    }
    pub fn install(&self, id: &str) -> Option<&Task> {
        self.find(|c| matches!(c, Command::Install { version, .. } if version == id))
    }
    pub fn installs(&self) -> impl Iterator<Item = String> + '_ {
        self.tasks.iter().filter_map(|t| match &t.command {
            Command::Install { version, .. } => Some(version.clone()),
            _ => None,
        })
    }
    pub fn on(&self, id: &str) -> Option<&Task> {
        self.find(|c| match c {
            Command::Install { version, .. } | Command::Part { version, .. } => version == id,
            Command::Repair { version } | Command::Move { version, .. } | Command::Remove { version } => version == id,
            _ => false,
        })
    }
    pub fn long(&self) -> Option<&Task> {
        self.find(|c| {
            let more = matches!(c, Command::Backup { .. } | Command::New { .. } | Command::Restore { .. });
            let one = matches!(c, Command::Install { .. } | Command::Update { check: false } | Command::Clean { .. });
            let care = matches!(c, Command::Part { .. } | Command::Repair { .. } | Command::Move { .. });
            one || more || care || matches!(c, Command::Use { dry: false, .. })
        })
    }
    pub fn idle(&self) -> bool {
        self.tasks.is_empty()
    }
    pub fn stop(&self) {
        self.tasks.iter().for_each(|t| t.job.stop());
    }
}
