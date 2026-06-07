use crate::session::Session;
use crate::store;

#[derive(Debug, PartialEq)]
pub enum Mode {
    Normal,
    Filter,
    Rename,
    ConfirmDelete,
}

pub struct App {
    pub sessions: Vec<Session>,
    pub filtered: Vec<usize>,   // indices into sessions
    pub selected: usize,        // index into filtered
    pub filter: String,
    pub mode: Mode,
    pub rename_input: String,
    pub scroll_offset: usize,
    pub detail_scroll: usize,
    pub status_msg: Option<String>,
    pub should_quit: bool,
}

impl App {
    pub fn new(sessions: Vec<Session>) -> Self {
        let filtered: Vec<usize> = (0..sessions.len()).collect();
        App {
            sessions,
            filtered,
            selected: 0,
            filter: String::new(),
            mode: Mode::Normal,
            rename_input: String::new(),
            scroll_offset: 0,
            detail_scroll: 0,
            status_msg: None,
            should_quit: false,
        }
    }

    pub fn selected_session(&self) -> Option<&Session> {
        self.filtered
            .get(self.selected)
            .and_then(|&i| self.sessions.get(i))
    }

    pub fn apply_filter(&mut self) {
        let q = self.filter.to_lowercase();
        self.filtered = self
            .sessions
            .iter()
            .enumerate()
            .filter(|(_, s)| {
                q.is_empty()
                    || s.title.to_lowercase().contains(&q)
                    || s.project_path.to_lowercase().contains(&q)
                    || s.id.contains(&q)
            })
            .map(|(i, _)| i)
            .collect();
        self.selected = 0;
        self.scroll_offset = 0;
    }

    pub fn move_up(&mut self) {
        if self.selected > 0 {
            self.selected -= 1;
            if self.selected < self.scroll_offset {
                self.scroll_offset = self.selected;
            }
        }
        self.detail_scroll = 0;
    }

    pub fn move_down(&mut self, visible_height: usize) {
        if self.selected + 1 < self.filtered.len() {
            self.selected += 1;
            if self.selected >= self.scroll_offset + visible_height {
                self.scroll_offset = self.selected + 1 - visible_height;
            }
        }
        self.detail_scroll = 0;
    }

    pub fn scroll_detail_up(&mut self) {
        self.detail_scroll = self.detail_scroll.saturating_sub(1);
    }

    pub fn scroll_detail_down(&mut self) {
        self.detail_scroll += 1;
    }

    pub fn confirm_delete(&mut self) {
        if let Some(session) = self.selected_session().cloned() {
            match store::delete_session(&session) {
                Ok(_) => {
                    let idx = self.filtered[self.selected];
                    self.sessions.remove(idx);
                    self.apply_filter();
                    self.status_msg = Some(format!("Deleted session {}", &session.id[..8]));
                }
                Err(e) => {
                    self.status_msg = Some(format!("Delete failed: {e}"));
                }
            }
        }
        self.mode = Mode::Normal;
    }

    pub fn confirm_rename(&mut self) {
        let name = self.rename_input.trim().to_string();
        if name.is_empty() {
            self.mode = Mode::Normal;
            return;
        }
        if let Some(session) = self.selected_session().cloned() {
            match store::rename_session(&session, &name) {
                Ok(_) => {
                    let idx = self.filtered[self.selected];
                    self.sessions[idx].title = name.clone();
                    self.status_msg = Some(format!("Renamed to \"{}\"", name));
                }
                Err(e) => {
                    self.status_msg = Some(format!("Rename failed: {e}"));
                }
            }
        }
        self.rename_input.clear();
        self.mode = Mode::Normal;
    }
}
