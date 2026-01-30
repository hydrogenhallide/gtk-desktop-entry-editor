use super::DesktopEntry;
use std::fs::File;
use std::io::{self, Write};
use std::path::Path;

pub fn write_desktop_file(entry: &DesktopEntry, path: &Path) -> io::Result<()> {
    let mut file = File::create(path)?;

    writeln!(file, "[Desktop Entry]")?;
    writeln!(file, "Type={}", entry.entry_type.as_str())?;
    writeln!(file, "Name={}", entry.name)?;

    if let Some(ref v) = entry.generic_name {
        writeln!(file, "GenericName={}", v)?;
    }
    if let Some(ref v) = entry.comment {
        writeln!(file, "Comment={}", v)?;
    }
    if let Some(ref v) = entry.icon {
        writeln!(file, "Icon={}", v)?;
    }
    if let Some(ref v) = entry.exec {
        writeln!(file, "Exec={}", v)?;
    }
    if let Some(ref v) = entry.try_exec {
        writeln!(file, "TryExec={}", v)?;
    }
    if let Some(ref v) = entry.path {
        writeln!(file, "Path={}", v)?;
    }

    if entry.terminal {
        writeln!(file, "Terminal=true")?;
    }
    if entry.no_display {
        writeln!(file, "NoDisplay=true")?;
    }
    if entry.hidden {
        writeln!(file, "Hidden=true")?;
    }
    if entry.startup_notify {
        writeln!(file, "StartupNotify=true")?;
    }

    if let Some(ref v) = entry.startup_wm_class {
        writeln!(file, "StartupWMClass={}", v)?;
    }

    if !entry.categories.is_empty() {
        writeln!(file, "Categories={};", entry.categories.join(";"))?;
    }
    if !entry.mime_types.is_empty() {
        writeln!(file, "MimeType={};", entry.mime_types.join(";"))?;
    }
    if !entry.keywords.is_empty() {
        writeln!(file, "Keywords={};", entry.keywords.join(";"))?;
    }

    if !entry.actions.is_empty() {
        let action_ids: Vec<&str> = entry.actions.iter().map(|a| a.id.as_str()).collect();
        writeln!(file, "Actions={};", action_ids.join(";"))?;
    }

    // Extra keys
    for (key, value) in &entry.extra_keys {
        writeln!(file, "{}={}", key, value)?;
    }

    // Action sections
    for action in &entry.actions {
        writeln!(file)?;
        writeln!(file, "[Desktop Action {}]", action.id)?;
        writeln!(file, "Name={}", action.name)?;
        if let Some(ref icon) = action.icon {
            writeln!(file, "Icon={}", icon)?;
        }
        writeln!(file, "Exec={}", action.exec)?;
    }

    Ok(())
}
