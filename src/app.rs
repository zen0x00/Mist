use std::path::PathBuf;
use std::rc::Rc;
use std::cell::RefCell;

pub type State = Rc<RefCell<AppState>>;

pub struct AppState {
    pub current_path: PathBuf,
    pub history: Vec<PathBuf>,
    pub history_index: usize,
    pub selection: Option<PathBuf>,
    pub search_active: bool,
    pub show_hidden: bool,
    /// Called whenever the current path changes (back, forward, or direct navigate).
    /// Args: (new_path, can_go_back, can_go_forward)
    pub on_navigate: Option<Box<dyn Fn(&PathBuf, bool, bool)>>,
}

impl AppState {
    pub fn new() -> Self {
        let home = dirs_next_home().unwrap_or_else(|| PathBuf::from("/"));
        Self {
            history: vec![home.clone()],
            history_index: 0,
            current_path: home,
            selection: None,
            search_active: false,
            show_hidden: false,
            on_navigate: None,
        }
    }

    pub fn navigate(&mut self, path: PathBuf) {
        self.history.truncate(self.history_index + 1);
        self.history.push(path.clone());
        self.history_index = self.history.len() - 1;
        self.current_path = path;
        self.selection = None;
        self.fire_navigate();
    }

    pub fn go_back(&mut self) -> Option<PathBuf> {
        if self.history_index > 0 {
            self.history_index -= 1;
            self.current_path = self.history[self.history_index].clone();
            self.fire_navigate();
            Some(self.current_path.clone())
        } else {
            None
        }
    }

    pub fn go_forward(&mut self) -> Option<PathBuf> {
        if self.history_index + 1 < self.history.len() {
            self.history_index += 1;
            self.current_path = self.history[self.history_index].clone();
            self.fire_navigate();
            Some(self.current_path.clone())
        } else {
            None
        }
    }

    fn fire_navigate(&self) {
        if let Some(cb) = &self.on_navigate {
            cb(&self.current_path, self.can_go_back(), self.can_go_forward());
        }
    }

    pub fn can_go_back(&self) -> bool {
        self.history_index > 0
    }

    pub fn can_go_forward(&self) -> bool {
        self.history_index + 1 < self.history.len()
    }

    pub fn toggle_hidden(&mut self) -> bool {
        self.show_hidden = !self.show_hidden;
        self.show_hidden
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

fn dirs_next_home() -> Option<PathBuf> {
    std::env::var("HOME").ok().map(PathBuf::from)
}
