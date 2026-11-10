//! 标签栏

pub struct TabItem {
    pub label: String,
    pub is_active: bool,
    pub is_modified: bool,
}

impl TabItem {
    pub fn new(label: &str) -> Self {
        Self {
            label: label.to_string(),
            is_active: false,
            is_modified: false,
        }
    }
}

pub struct TabBar {
    tabs: Vec<TabItem>,
    active_index: usize,
}

impl TabBar {
    pub fn new() -> Self {
        Self {
            tabs: Vec::new(),
            active_index: 0,
        }
    }

    pub fn add_tab(&mut self, label: &str) {
        for tab in &mut self.tabs {
            tab.is_active = false;
        }
        self.tabs.push(TabItem::new(label));
        self.active_index = self.tabs.len() - 1;
        self.tabs[self.active_index].is_active = true;
    }

    pub fn close_tab(&mut self, index: usize) {
        if self.tabs.len() > 1 {
            self.tabs.remove(index);
            if self.active_index >= self.tabs.len() {
                self.active_index = self.tabs.len() - 1;
            }
            self.tabs[self.active_index].is_active = true;
        }
    }

    pub fn active_index(&self) -> usize {
        self.active_index
    }

    pub fn len(&self) -> usize {
        self.tabs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tabs.is_empty()
    }
}
