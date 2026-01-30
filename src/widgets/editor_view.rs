use crate::desktop_entry::DesktopEntry;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;

#[derive(Clone)]
pub struct EditorView {
    pub container: gtk4::Box,
    pub header_title: gtk4::Label,
    pub save_btn: gtk4::Button,
    pub delete_btn: gtk4::Button,

    // Fields
    pub name_row: adw::EntryRow,
    pub generic_name_row: adw::EntryRow,
    pub comment_row: adw::EntryRow,
    pub exec_row: adw::EntryRow,
    pub try_exec_row: adw::EntryRow,
    pub icon_row: adw::EntryRow,
    pub path_row: adw::EntryRow,
    pub startup_wm_class_row: adw::EntryRow,
    pub categories_row: adw::EntryRow,
    pub mime_types_row: adw::EntryRow,
    pub keywords_row: adw::EntryRow,
    pub terminal_row: adw::SwitchRow,
    pub no_display_row: adw::SwitchRow,
    pub hidden_row: adw::SwitchRow,
    pub startup_notify_row: adw::SwitchRow,
}

impl EditorView {
    pub fn new() -> Self {
        let container = gtk4::Box::builder()
            .orientation(gtk4::Orientation::Vertical)
            .build();

        // Header bar
        let header = adw::HeaderBar::new();
        let header_title = gtk4::Label::new(Some("Select an entry"));
        header.set_title_widget(Some(&header_title));

        let save_btn = gtk4::Button::builder()
            .label("Save")
            .sensitive(false)
            .build();
        save_btn.add_css_class("suggested-action");
        header.pack_end(&save_btn);

        let delete_btn = gtk4::Button::builder()
            .icon_name("user-trash-symbolic")
            .tooltip_text("Delete entry")
            .sensitive(false)
            .build();
        header.pack_end(&delete_btn);

        container.append(&header);

        // Preferences page
        let prefs_page = adw::PreferencesPage::new();

        // Basic Info Group
        let basic_group = adw::PreferencesGroup::builder()
            .title("Basic Information")
            .build();

        let name_row = adw::EntryRow::builder().title("Name").build();
        basic_group.add(&name_row);

        let generic_name_row = adw::EntryRow::builder().title("Generic Name").build();
        basic_group.add(&generic_name_row);

        let comment_row = adw::EntryRow::builder().title("Comment").build();
        basic_group.add(&comment_row);

        let keywords_row = adw::EntryRow::builder()
            .title("Keywords")
            .build();
        basic_group.add(&keywords_row);

        prefs_page.add(&basic_group);

        // Execution Group
        let exec_group = adw::PreferencesGroup::builder()
            .title("Execution")
            .build();

        let exec_row = adw::EntryRow::builder().title("Exec").build();
        let exec_browse = gtk4::Button::builder()
            .icon_name("folder-open-symbolic")
            .valign(gtk4::Align::Center)
            .tooltip_text("Browse for executable")
            .build();
        exec_browse.add_css_class("flat");
        exec_row.add_suffix(&exec_browse);
        exec_group.add(&exec_row);

        // File chooser for Exec
        {
            let exec_row = exec_row.clone();
            exec_browse.connect_clicked(move |btn| {
                let dialog = gtk4::FileDialog::builder()
                    .title("Select Executable")
                    .build();

                let exec_row = exec_row.clone();
                let window = btn.root().and_downcast::<gtk4::Window>();
                dialog.open(window.as_ref(), gtk4::gio::Cancellable::NONE, move |result| {
                    if let Ok(file) = result {
                        if let Some(path) = file.path() {
                            exec_row.set_text(&path.to_string_lossy());
                        }
                    }
                });
            });
        }

        let try_exec_row = adw::EntryRow::builder().title("TryExec").build();
        exec_group.add(&try_exec_row);

        let path_row = adw::EntryRow::builder().title("Working Directory").build();
        exec_group.add(&path_row);

        let terminal_row = adw::SwitchRow::builder()
            .title("Run in Terminal")
            .build();
        exec_group.add(&terminal_row);

        prefs_page.add(&exec_group);

        // Appearance Group
        let appearance_group = adw::PreferencesGroup::builder()
            .title("Appearance")
            .build();

        let icon_row = adw::EntryRow::builder().title("Icon").build();
        let icon_browse = gtk4::Button::builder()
            .icon_name("folder-open-symbolic")
            .valign(gtk4::Align::Center)
            .tooltip_text("Browse for icon file")
            .build();
        icon_browse.add_css_class("flat");
        icon_row.add_suffix(&icon_browse);
        appearance_group.add(&icon_row);

        // File chooser for Icon
        {
            let icon_row = icon_row.clone();
            icon_browse.connect_clicked(move |btn| {
                let filter = gtk4::FileFilter::new();
                filter.add_mime_type("image/*");
                filter.set_name(Some("Images"));

                let filters = gtk4::gio::ListStore::new::<gtk4::FileFilter>();
                filters.append(&filter);

                let initial_folder = gtk4::gio::File::for_path("/usr/share/icons");

                let dialog = gtk4::FileDialog::builder()
                    .title("Select Icon")
                    .filters(&filters)
                    .initial_folder(&initial_folder)
                    .build();

                let icon_row = icon_row.clone();
                let window = btn.root().and_downcast::<gtk4::Window>();
                dialog.open(window.as_ref(), gtk4::gio::Cancellable::NONE, move |result| {
                    if let Ok(file) = result {
                        if let Some(path) = file.path() {
                            icon_row.set_text(&path.to_string_lossy());
                        }
                    }
                });
            });
        }

        let categories_row = adw::EntryRow::builder()
            .title("Categories")
            .build();
        appearance_group.add(&categories_row);

        let no_display_row = adw::SwitchRow::builder()
            .title("No Display")
            .subtitle("Hide from application menus")
            .build();
        appearance_group.add(&no_display_row);

        let hidden_row = adw::SwitchRow::builder()
            .title("Hidden")
            .subtitle("Completely hide this entry")
            .build();
        appearance_group.add(&hidden_row);

        prefs_page.add(&appearance_group);

        // Advanced Group
        let advanced_group = adw::PreferencesGroup::builder()
            .title("Advanced")
            .build();

        let startup_notify_row = adw::SwitchRow::builder()
            .title("Startup Notification")
            .build();
        advanced_group.add(&startup_notify_row);

        let startup_wm_class_row = adw::EntryRow::builder()
            .title("Startup WM Class")
            .build();
        advanced_group.add(&startup_wm_class_row);

        let mime_types_row = adw::EntryRow::builder()
            .title("MIME Types")
            .build();
        advanced_group.add(&mime_types_row);

        prefs_page.add(&advanced_group);

        // Scroll container
        let scroll = gtk4::ScrolledWindow::builder()
            .vexpand(true)
            .child(&prefs_page)
            .build();
        container.append(&scroll);

        Self {
            container,
            header_title,
            save_btn,
            delete_btn,
            name_row,
            generic_name_row,
            comment_row,
            exec_row,
            try_exec_row,
            icon_row,
            path_row,
            startup_wm_class_row,
            categories_row,
            mime_types_row,
            keywords_row,
            terminal_row,
            no_display_row,
            hidden_row,
            startup_notify_row,
        }
    }

    pub fn load_entry(&self, entry: &DesktopEntry) {
        self.header_title.set_label(&entry.name);
        self.name_row.set_text(&entry.name);
        self.generic_name_row.set_text(entry.generic_name.as_deref().unwrap_or(""));
        self.comment_row.set_text(entry.comment.as_deref().unwrap_or(""));
        self.exec_row.set_text(entry.exec.as_deref().unwrap_or(""));
        self.try_exec_row.set_text(entry.try_exec.as_deref().unwrap_or(""));
        self.icon_row.set_text(entry.icon.as_deref().unwrap_or(""));
        self.path_row.set_text(entry.path.as_deref().unwrap_or(""));
        self.startup_wm_class_row.set_text(entry.startup_wm_class.as_deref().unwrap_or(""));
        self.categories_row.set_text(&entry.categories.join(";"));
        self.mime_types_row.set_text(&entry.mime_types.join(";"));
        self.keywords_row.set_text(&entry.keywords.join(";"));
        self.terminal_row.set_active(entry.terminal);
        self.no_display_row.set_active(entry.no_display);
        self.hidden_row.set_active(entry.hidden);
        self.startup_notify_row.set_active(entry.startup_notify);

        self.save_btn.set_sensitive(true);
        self.delete_btn.set_sensitive(true);
    }

    pub fn get_entry(&self) -> DesktopEntry {
        let parse_list = |s: String| -> Vec<String> {
            s.split(';')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        };

        DesktopEntry {
            name: self.name_row.text().to_string(),
            generic_name: non_empty(self.generic_name_row.text().to_string()),
            comment: non_empty(self.comment_row.text().to_string()),
            exec: non_empty(self.exec_row.text().to_string()),
            try_exec: non_empty(self.try_exec_row.text().to_string()),
            icon: non_empty(self.icon_row.text().to_string()),
            path: non_empty(self.path_row.text().to_string()),
            startup_wm_class: non_empty(self.startup_wm_class_row.text().to_string()),
            categories: parse_list(self.categories_row.text().to_string()),
            mime_types: parse_list(self.mime_types_row.text().to_string()),
            keywords: parse_list(self.keywords_row.text().to_string()),
            terminal: self.terminal_row.is_active(),
            no_display: self.no_display_row.is_active(),
            hidden: self.hidden_row.is_active(),
            startup_notify: self.startup_notify_row.is_active(),
            ..Default::default()
        }
    }

    pub fn clear(&self) {
        self.header_title.set_label("Select an entry");
        self.name_row.set_text("");
        self.generic_name_row.set_text("");
        self.comment_row.set_text("");
        self.exec_row.set_text("");
        self.try_exec_row.set_text("");
        self.icon_row.set_text("");
        self.path_row.set_text("");
        self.startup_wm_class_row.set_text("");
        self.categories_row.set_text("");
        self.mime_types_row.set_text("");
        self.keywords_row.set_text("");
        self.terminal_row.set_active(false);
        self.no_display_row.set_active(false);
        self.hidden_row.set_active(false);
        self.startup_notify_row.set_active(false);
        self.save_btn.set_sensitive(false);
        self.delete_btn.set_sensitive(false);
    }
}

fn non_empty(s: String) -> Option<String> {
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}
