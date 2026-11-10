//! 基础 UI 组件

pub struct Button {
    pub label: String,
    pub enabled: bool,
}

impl Button {
    pub fn new(label: &str) -> Self {
        Self {
            label: label.to_string(),
            enabled: true,
        }
    }
}

pub struct Input {
    pub text: String,
    pub placeholder: String,
}

impl Input {
    pub fn new(placeholder: &str) -> Self {
        Self {
            text: String::new(),
            placeholder: placeholder.to_string(),
        }
    }
}

pub struct Modal {
    pub visible: bool,
    pub title: String,
}

impl Modal {
    pub fn new(title: &str) -> Self {
        Self {
            visible: false,
            title: title.to_string(),
        }
    }
}
