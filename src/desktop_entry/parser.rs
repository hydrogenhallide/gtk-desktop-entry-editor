use super::{DesktopAction, DesktopEntry, EntryType};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ParseError {
    #[error("Failed to read file: {0}")]
    Io(#[from] std::io::Error),
    #[error("Missing required field: {0}")]
    MissingField(String),
}

pub fn parse_desktop_file(path: &Path) -> Result<DesktopEntry, ParseError> {
    let content = fs::read_to_string(path)?;
    parse_desktop_content(&content)
}

fn parse_desktop_content(content: &str) -> Result<DesktopEntry, ParseError> {
    let mut sections: HashMap<String, HashMap<String, String>> = HashMap::new();
    let mut current_section = String::new();

    for line in content.lines() {
        let line = line.trim();

        // Skip empty lines and comments
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        // Section header
        if line.starts_with('[') && line.ends_with(']') {
            current_section = line[1..line.len()-1].to_string();
            sections.entry(current_section.clone()).or_default();
            continue;
        }

        // Key=Value
        if let Some(eq_pos) = line.find('=') {
            let key = line[..eq_pos].trim().to_string();
            let value = line[eq_pos+1..].trim().to_string();
            if !current_section.is_empty() {
                sections.get_mut(&current_section).unwrap().insert(key, value);
            }
        }
    }

    let desktop_entry = sections.get("Desktop Entry")
        .ok_or_else(|| ParseError::MissingField("Desktop Entry section".into()))?;

    let name = desktop_entry.get("Name")
        .ok_or_else(|| ParseError::MissingField("Name".into()))?
        .clone();

    let entry_type = desktop_entry.get("Type")
        .map(|s| EntryType::from_str(s))
        .unwrap_or_default();

    // Parse actions
    let action_ids: Vec<String> = desktop_entry.get("Actions")
        .map(|s| s.split(';').filter(|s| !s.is_empty()).map(|s| s.to_string()).collect())
        .unwrap_or_default();

    let mut actions = Vec::new();
    for action_id in action_ids {
        let section_name = format!("Desktop Action {}", action_id);
        if let Some(action_section) = sections.get(&section_name) {
            actions.push(DesktopAction {
                id: action_id.clone(),
                name: action_section.get("Name").cloned().unwrap_or(action_id),
                icon: action_section.get("Icon").cloned(),
                exec: action_section.get("Exec").cloned().unwrap_or_default(),
            });
        }
    }

    Ok(DesktopEntry {
        entry_type,
        name,
        generic_name: desktop_entry.get("GenericName").cloned(),
        comment: desktop_entry.get("Comment").cloned(),
        icon: desktop_entry.get("Icon").cloned(),
        exec: desktop_entry.get("Exec").cloned(),
        try_exec: desktop_entry.get("TryExec").cloned(),
        path: desktop_entry.get("Path").cloned(),
        terminal: parse_bool(desktop_entry.get("Terminal")),
        no_display: parse_bool(desktop_entry.get("NoDisplay")),
        hidden: parse_bool(desktop_entry.get("Hidden")),
        startup_notify: parse_bool(desktop_entry.get("StartupNotify")),
        startup_wm_class: desktop_entry.get("StartupWMClass").cloned(),
        categories: parse_list(desktop_entry.get("Categories")),
        mime_types: parse_list(desktop_entry.get("MimeType")),
        keywords: parse_list(desktop_entry.get("Keywords")),
        actions,
        extra_keys: HashMap::new(),
    })
}

fn parse_bool(value: Option<&String>) -> bool {
    value.map(|s| s.eq_ignore_ascii_case("true")).unwrap_or(false)
}

fn parse_list(value: Option<&String>) -> Vec<String> {
    value
        .map(|s| s.split(';').filter(|s| !s.is_empty()).map(|s| s.to_string()).collect())
        .unwrap_or_default()
}
