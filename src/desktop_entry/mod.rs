mod parser;
mod writer;

pub use parser::{parse_desktop_file, ParseError};
pub use writer::write_desktop_file;

use std::collections::HashMap;

#[derive(Debug, Clone, Default)]
pub struct DesktopEntry {
    pub entry_type: EntryType,
    pub name: String,
    pub generic_name: Option<String>,
    pub comment: Option<String>,
    pub icon: Option<String>,
    pub exec: Option<String>,
    pub try_exec: Option<String>,
    pub path: Option<String>,
    pub terminal: bool,
    pub no_display: bool,
    pub hidden: bool,
    pub startup_notify: bool,
    pub startup_wm_class: Option<String>,
    pub categories: Vec<String>,
    pub mime_types: Vec<String>,
    pub keywords: Vec<String>,
    pub actions: Vec<DesktopAction>,
    // Preserve unknown keys for round-trip
    pub extra_keys: HashMap<String, String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EntryType {
    #[default]
    Application,
    Link,
    Directory,
}

impl EntryType {
    pub fn as_str(&self) -> &'static str {
        match self {
            EntryType::Application => "Application",
            EntryType::Link => "Link",
            EntryType::Directory => "Directory",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "Link" => EntryType::Link,
            "Directory" => EntryType::Directory,
            _ => EntryType::Application,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct DesktopAction {
    pub id: String,
    pub name: String,
    pub icon: Option<String>,
    pub exec: String,
}
