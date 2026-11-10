//! 会话侧边栏

pub struct SessionListItem {
    pub name: String,
    pub is_connected: bool,
    pub is_active: bool,
}

impl SessionListItem {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            is_connected: false,
            is_active: false,
        }
    }
}

pub struct Sidebar {
    sessions: Vec<SessionListItem>,
}

impl Sidebar {
    pub fn new() -> Self {
        Self {
            sessions: Vec::new(),
        }
    }

    pub fn add_session(&mut self, name: &str) {
        self.sessions.push(SessionListItem::new(name));
    }

    pub fn remove_session(&mut self, index: usize) {
        self.sessions.remove(index);
    }
}
