use crate::users::User;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tab {
    Users,
    Status,
    Config,
    Logs,
}

impl Tab {
    pub fn titles() -> &'static [&'static str] {
        &["[1] Users", "[2] Status", "[3] Config", "[4] Logs"]
    }

    pub fn index(self) -> usize {
        match self {
            Tab::Users => 0,
            Tab::Status => 1,
            Tab::Config => 2,
            Tab::Logs => 3,
        }
    }

    pub fn from_index(i: usize) -> Self {
        match i {
            0 => Tab::Users,
            1 => Tab::Status,
            2 => Tab::Config,
            3 => Tab::Logs,
            _ => Tab::Users,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Popup {
    None,
    AddUser { username: String, password: String, focused_field: AddField },
    ChangePassword { username: String, password: String },
    ConfirmDelete { username: String },
    Message { text: String, is_error: bool },
}

#[derive(Debug, Clone, PartialEq)]
pub enum AddField {
    Username,
    Password,
}

pub struct App {
    pub tab: Tab,
    pub popup: Popup,

    // Users tab
    pub users: Vec<User>,
    pub user_selected: usize,
    #[allow(dead_code)]
    pub users_loading: bool,

    // Status tab
    pub service_status: ServiceStatus,
    pub service_output: String,

    // Config tab
    pub config_text: String,
    pub config_scroll: u16,

    // Logs tab
    pub logs: Vec<String>,
    pub logs_scroll: u16,
    pub logs_follow: bool,

    pub should_quit: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ServiceStatus {
    Unknown,
    Running,
    Stopped,
    Failed,
}

impl ServiceStatus {
    pub fn label(&self) -> &'static str {
        match self {
            ServiceStatus::Unknown => "UNKNOWN",
            ServiceStatus::Running => "RUNNING",
            ServiceStatus::Stopped => "STOPPED",
            ServiceStatus::Failed => "FAILED",
        }
    }
}

impl App {
    pub fn new() -> Self {
        App {
            tab: Tab::Users,
            popup: Popup::None,
            users: vec![],
            user_selected: 0,
            users_loading: false,
            service_status: ServiceStatus::Unknown,
            service_output: String::new(),
            config_text: String::new(),
            config_scroll: 0,
            logs: vec![],
            logs_scroll: 0,
            logs_follow: true,
            should_quit: false,
        }
    }

    pub fn select_tab(&mut self, tab: Tab) {
        self.tab = tab;
    }

    pub fn next_tab(&mut self) {
        let i = (self.tab.index() + 1) % 4;
        self.tab = Tab::from_index(i);
    }

    pub fn prev_tab(&mut self) {
        let i = if self.tab.index() == 0 { 3 } else { self.tab.index() - 1 };
        self.tab = Tab::from_index(i);
    }

    pub fn user_up(&mut self) {
        if self.user_selected > 0 {
            self.user_selected -= 1;
        }
    }

    pub fn user_down(&mut self) {
        if !self.users.is_empty() && self.user_selected < self.users.len() - 1 {
            self.user_selected += 1;
        }
    }

    pub fn selected_username(&self) -> Option<String> {
        self.users.get(self.user_selected).map(|u| u.name.clone())
    }

    pub fn show_message(&mut self, text: impl Into<String>, is_error: bool) {
        self.popup = Popup::Message { text: text.into(), is_error };
    }

    pub fn open_add_user(&mut self) {
        self.popup = Popup::AddUser {
            username: String::new(),
            password: String::new(),
            focused_field: AddField::Username,
        };
    }

    pub fn open_change_password(&mut self) {
        if let Some(name) = self.selected_username() {
            self.popup = Popup::ChangePassword { username: name, password: String::new() };
        }
    }

    pub fn open_confirm_delete(&mut self) {
        if let Some(name) = self.selected_username() {
            self.popup = Popup::ConfirmDelete { username: name };
        }
    }

    pub fn close_popup(&mut self) {
        self.popup = Popup::None;
    }

    pub fn config_scroll_up(&mut self) {
        self.config_scroll = self.config_scroll.saturating_sub(3);
    }

    pub fn config_scroll_down(&mut self) {
        self.config_scroll += 3;
    }

    pub fn logs_scroll_up(&mut self) {
        self.logs_follow = false;
        self.logs_scroll = self.logs_scroll.saturating_sub(3);
    }

    pub fn logs_scroll_down(&mut self) {
        self.logs_scroll += 3;
    }

    pub fn logs_scroll_bottom(&mut self) {
        self.logs_follow = true;
        let len = self.logs.len() as u16;
        self.logs_scroll = len.saturating_sub(1);
    }
}
