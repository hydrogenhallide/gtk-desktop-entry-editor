use crate::desktop_entry::parse_desktop_file;
use std::collections::HashMap;
use std::path::PathBuf;
use walkdir::WalkDir;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryLocation {
    User,
    System,
    FlatpakUser,
    FlatpakSystem,
    Snap,
}

impl EntryLocation {
    pub fn path(&self) -> PathBuf {
        match self {
            EntryLocation::User => dirs_next::data_local_dir()
                .unwrap_or_else(|| PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".local/share"))
                .join("applications"),
            EntryLocation::System => PathBuf::from("/usr/share/applications"),
            EntryLocation::FlatpakUser => dirs_next::data_local_dir()
                .unwrap_or_else(|| PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".local/share"))
                .join("flatpak/exports/share/applications"),
            EntryLocation::FlatpakSystem => PathBuf::from("/var/lib/flatpak/exports/share/applications"),
            EntryLocation::Snap => PathBuf::from("/var/lib/snapd/desktop/applications"),
        }
    }

    pub fn is_editable(&self) -> bool {
        matches!(self, EntryLocation::User)
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            EntryLocation::User => "User",
            EntryLocation::System => "System",
            EntryLocation::FlatpakUser => "Flatpak (User)",
            EntryLocation::FlatpakSystem => "Flatpak",
            EntryLocation::Snap => "Snap",
        }
    }
}

#[derive(Debug, Clone)]
pub struct EntryInfo {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub location: EntryLocation,
    pub path: PathBuf,
    pub is_editable: bool,
    pub no_display: bool,
}

pub fn scan_all_entries() -> Vec<EntryInfo> {
    let mut entries = Vec::new();
    let mut seen_ids: HashMap<String, usize> = HashMap::new();

    let locations = [
        EntryLocation::User,
        EntryLocation::System,
        EntryLocation::FlatpakUser,
        EntryLocation::FlatpakSystem,
        EntryLocation::Snap,
    ];

    for location in locations {
        let dir = location.path();
        if !dir.exists() {
            continue;
        }

        for entry in WalkDir::new(&dir)
            .max_depth(1)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let path = entry.path();
            if path.extension().map(|e| e == "desktop").unwrap_or(false) {
                if let Some(info) = parse_entry_info(path, location) {
                    if let Some(&existing_idx) = seen_ids.get(&info.id) {
                        // User entries override system entries
                        if location == EntryLocation::User {
                            entries[existing_idx] = info;
                        }
                    } else {
                        seen_ids.insert(info.id.clone(), entries.len());
                        entries.push(info);
                    }
                }
            }
        }
    }

    // Sort by name
    entries.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    entries
}

fn parse_entry_info(path: &std::path::Path, location: EntryLocation) -> Option<EntryInfo> {
    let entry = parse_desktop_file(path).ok()?;

    let id = path.file_stem()?.to_str()?.to_string();

    Some(EntryInfo {
        id,
        name: entry.name,
        icon: entry
            .icon
            .unwrap_or_else(|| "application-x-executable".to_string()),
        location,
        path: path.to_path_buf(),
        is_editable: location.is_editable(),
        no_display: entry.no_display || entry.hidden,
    })
}
