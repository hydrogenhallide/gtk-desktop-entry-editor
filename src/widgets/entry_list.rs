use crate::sources::EntryInfo;
use gtk4::glib;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;

#[derive(Clone)]
pub struct EntryList {
    pub container: gtk4::Box,
    pub listbox: gtk4::ListBox,
    pub search_entry: gtk4::SearchEntry,
    pub show_hidden_switch: gtk4::Switch,
}

impl EntryList {
    pub fn new() -> Self {
        let container = gtk4::Box::builder()
            .orientation(gtk4::Orientation::Vertical)
            .build();

        // Search
        let search_entry = gtk4::SearchEntry::builder()
            .placeholder_text("Search applications...")
            .margin_start(8)
            .margin_end(8)
            .margin_top(8)
            .margin_bottom(8)
            .build();
        container.append(&search_entry);

        // Show hidden toggle
        let hidden_box = gtk4::Box::builder()
            .orientation(gtk4::Orientation::Horizontal)
            .spacing(8)
            .margin_start(8)
            .margin_end(8)
            .margin_bottom(12)
            .build();
        let hidden_label = gtk4::Label::new(Some("Show hidden"));
        hidden_label.add_css_class("dim-label");
        let show_hidden_switch = gtk4::Switch::new();
        hidden_box.append(&hidden_label);
        hidden_box.append(&show_hidden_switch);
        container.append(&hidden_box);

        // ListBox in ScrolledWindow
        let listbox = gtk4::ListBox::builder()
            .selection_mode(gtk4::SelectionMode::Single)
            .build();
        listbox.add_css_class("navigation-sidebar");

        let scroll = gtk4::ScrolledWindow::builder()
            .vexpand(true)
            .child(&listbox)
            .build();
        container.append(&scroll);

        Self {
            container,
            listbox,
            search_entry,
            show_hidden_switch,
        }
    }

    pub fn populate(&self, entries: &[EntryInfo], show_hidden: bool) {
        // Clear existing
        while let Some(child) = self.listbox.first_child() {
            self.listbox.remove(&child);
        }

        for info in entries.iter().filter(|e| show_hidden || !e.no_display) {
            let row = adw::ActionRow::builder()
                .title(glib::markup_escape_text(&info.name))
                .activatable(true)
                .build();

            // Icon
            let icon = gtk4::Image::builder()
                .icon_name(&info.icon)
                .pixel_size(32)
                .build();
            row.add_prefix(&icon);

            // Location label
            let location_label = gtk4::Label::new(Some(info.location.display_name()));
            location_label.add_css_class("dim-label");
            location_label.add_css_class("caption");
            location_label.set_valign(gtk4::Align::Center);
            row.add_suffix(&location_label);

            // Store the entry ID on the row for lookup
            row.set_widget_name(&info.id);

            self.listbox.append(&row);
        }
    }
}
