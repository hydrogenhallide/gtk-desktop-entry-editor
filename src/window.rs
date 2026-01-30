use crate::desktop_entry::{parse_desktop_file, write_desktop_file, DesktopEntry};
use crate::sources::{scan_all_entries, EntryInfo, EntryLocation};
use crate::widgets::{EditorView, EntryList};
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

struct AppState {
    entries: Vec<EntryInfo>,
    selected_index: Option<usize>,
    current_entry: Option<DesktopEntry>,
}

pub fn build_window(app: &adw::Application) -> adw::ApplicationWindow {
    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Desktop Entry Editor")
        .default_width(900)
        .default_height(600)
        .build();

    // State
    let state = Rc::new(RefCell::new(AppState {
        entries: scan_all_entries(),
        selected_index: None,
        current_entry: None,
    }));

    // Split view
    let split_view = adw::NavigationSplitView::new();
    split_view.set_min_sidebar_width(280.0);
    split_view.set_max_sidebar_width(400.0);

    // Sidebar
    let sidebar_box = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Vertical)
        .build();

    let sidebar_header = adw::HeaderBar::new();
    let sidebar_title = gtk4::Label::new(Some("Applications"));
    sidebar_header.set_title_widget(Some(&sidebar_title));

    // New entry button
    let new_btn = gtk4::Button::builder()
        .icon_name("list-add-symbolic")
        .tooltip_text("Create new entry")
        .build();
    sidebar_header.pack_start(&new_btn);

    // Refresh button
    let refresh_btn = gtk4::Button::builder()
        .icon_name("view-refresh-symbolic")
        .tooltip_text("Refresh list")
        .build();
    sidebar_header.pack_end(&refresh_btn);

    sidebar_box.append(&sidebar_header);

    let entry_list = EntryList::new();
    sidebar_box.append(&entry_list.container);

    // Populate list
    entry_list.populate(&state.borrow().entries, false);

    let sidebar_page = adw::NavigationPage::builder()
        .title("Applications")
        .child(&sidebar_box)
        .build();

    // Editor
    let editor_view = EditorView::new();
    let content_page = adw::NavigationPage::builder()
        .title("Editor")
        .child(&editor_view.container)
        .build();

    split_view.set_sidebar(Some(&sidebar_page));
    split_view.set_content(Some(&content_page));

    // Selection handler
    {
        let state = Rc::clone(&state);
        let editor_view = editor_view.clone();
        let split_view = split_view.clone();

        entry_list.listbox.connect_row_selected(move |_, row| {
            if let Some(row) = row {
                // Get the entry ID from the row's name
                let entry_id = row.widget_name().to_string();
                let mut state = state.borrow_mut();

                // Find the entry by ID
                if let Some(idx) = state.entries.iter().position(|e| e.id == entry_id) {
                    let info = &state.entries[idx];
                    if let Ok(entry) = parse_desktop_file(&info.path) {
                        state.selected_index = Some(idx);
                        state.current_entry = Some(entry.clone());
                        editor_view.load_entry(&entry);
                        split_view.set_show_content(true);
                    }
                }
            }
        });
    }

    // Save handler
    {
        let state = Rc::clone(&state);
        let editor_view_for_save = editor_view.clone();
        let entry_list_for_save = entry_list.clone();
        let window_for_save = window.clone();

        editor_view.save_btn.clone().connect_clicked(move |_| {
            let mut state = state.borrow_mut();
            if let Some(idx) = state.selected_index {
                let entry = editor_view_for_save.get_entry();
                let info = &state.entries[idx];
                let was_system = !info.is_editable;

                // Determine save path
                let save_path = if info.is_editable {
                    info.path.clone()
                } else {
                    // Save to user location
                    let user_dir = EntryLocation::User.path();
                    if let Err(e) = std::fs::create_dir_all(&user_dir) {
                        show_error(&window_for_save, &format!("Failed to create directory: {}", e));
                        return;
                    }
                    user_dir.join(format!("{}.desktop", info.id))
                };

                match write_desktop_file(&entry, &save_path) {
                    Ok(_) => {
                        state.current_entry = Some(entry.clone());

                        // Update entry info if it was a system entry
                        if was_system {
                            let info = &mut state.entries[idx];
                            info.path = save_path;
                            info.location = EntryLocation::User;
                            info.is_editable = true;

                            // Update the name in case it changed
                            info.name = entry.name.clone();

                            // Refresh list to show updated location
                            let show_hidden = entry_list_for_save.show_hidden_switch.is_active();
                            entry_list_for_save.populate(&state.entries, show_hidden);
                        }

                        eprintln!("Saved successfully");
                    }
                    Err(e) => {
                        show_error(&window_for_save, &format!("Failed to save: {}", e));
                    }
                }
            }
        });
    }

    // Delete handler
    {
        let state = Rc::clone(&state);
        let editor_view_for_delete = editor_view.clone();
        let entry_list_for_delete = entry_list.clone();
        let window_for_delete = window.clone();

        editor_view.delete_btn.clone().connect_clicked(move |_| {
            let state_ref = state.borrow();
            if state_ref.selected_index.is_some() {
                drop(state_ref);

                let state = Rc::clone(&state);
                let editor_view = editor_view_for_delete.clone();
                let entry_list = entry_list_for_delete.clone();
                let window = window_for_delete.clone();

                // Confirm dialog
                let dialog = adw::AlertDialog::builder()
                    .heading("Delete Entry?")
                    .body("This will permanently delete this desktop entry.")
                    .build();
                dialog.add_response("cancel", "Cancel");
                dialog.add_response("delete", "Delete");
                dialog.set_response_appearance("delete", adw::ResponseAppearance::Destructive);

                let window_for_dialog = window.clone();
                dialog.connect_response(None, move |_, response| {
                    if response == "delete" {
                        let mut state = state.borrow_mut();
                        if let Some(idx) = state.selected_index {
                            let info = &state.entries[idx];
                            if let Err(e) = std::fs::remove_file(&info.path) {
                                show_error(&window_for_dialog, &format!("Failed to delete: {}", e));
                                return;
                            }
                            // Rescan - if there's a system version, it will reappear
                            state.entries = scan_all_entries();
                            state.selected_index = None;
                            state.current_entry = None;
                            let show_hidden = entry_list.show_hidden_switch.is_active();
                            entry_list.populate(&state.entries, show_hidden);
                            editor_view.clear();
                            eprintln!("Entry deleted");
                        }
                    }
                });

                dialog.present(Some(&window));
            }
        });
    }

    // New entry handler
    {
        let state = Rc::clone(&state);
        let editor_view_for_new = editor_view.clone();
        let entry_list_for_new = entry_list.clone();
        let split_view_for_new = split_view.clone();
        let window_for_new = window.clone();

        new_btn.connect_clicked(move |_| {
            // Create dialog for filename
            let dialog = adw::AlertDialog::builder()
                .heading("New Desktop Entry")
                .body("Enter a filename (without .desktop extension)")
                .build();

            let entry_widget = gtk4::Entry::new();
            entry_widget.set_placeholder_text(Some("my-application"));
            dialog.set_extra_child(Some(&entry_widget));

            dialog.add_response("cancel", "Cancel");
            dialog.add_response("create", "Create");
            dialog.set_response_appearance("create", adw::ResponseAppearance::Suggested);
            dialog.set_default_response(Some("create"));

            let state = Rc::clone(&state);
            let editor_view = editor_view_for_new.clone();
            let entry_list = entry_list_for_new.clone();
            let split_view = split_view_for_new.clone();
            let window_for_dialog = window_for_new.clone();
            let show_hidden = entry_list.show_hidden_switch.is_active();

            dialog.connect_response(None, move |_, response| {
                if response == "create" {
                    let filename = entry_widget.text().to_string();
                    if filename.is_empty() {
                        show_error(&window_for_dialog, "Filename cannot be empty");
                        return;
                    }

                    let user_dir = EntryLocation::User.path();
                    if let Err(e) = std::fs::create_dir_all(&user_dir) {
                        show_error(&window_for_dialog, &format!("Failed to create directory: {}", e));
                        return;
                    }

                    let path = user_dir.join(format!("{}.desktop", filename));
                    if path.exists() {
                        show_error(&window_for_dialog, "A file with this name already exists");
                        return;
                    }

                    let new_entry = DesktopEntry {
                        name: filename.clone(),
                        ..Default::default()
                    };

                    if let Err(e) = write_desktop_file(&new_entry, &path) {
                        show_error(&window_for_dialog, &format!("Failed to create: {}", e));
                        return;
                    }

                    // Refresh and select new entry
                    let mut state = state.borrow_mut();
                    state.entries = scan_all_entries();
                    entry_list.populate(&state.entries, show_hidden);

                    // Find and select the new entry
                    if let Some(idx) = state.entries.iter().position(|e| e.id == filename) {
                        state.selected_index = Some(idx);
                        state.current_entry = Some(new_entry.clone());
                        editor_view.load_entry(&new_entry);
                        split_view.set_show_content(true);
                    }

                    eprintln!("Entry created");
                }
            });

            dialog.present(Some(&window_for_new));
        });
    }

    // Refresh handler
    {
        let state = Rc::clone(&state);
        let entry_list = entry_list.clone();

        refresh_btn.connect_clicked(move |_| {
            let mut state = state.borrow_mut();
            state.entries = scan_all_entries();
            let show_hidden = entry_list.show_hidden_switch.is_active();
            entry_list.populate(&state.entries, show_hidden);
        });
    }

    // Search handler
    {
        let state = Rc::clone(&state);
        let entry_list_for_search = entry_list.clone();

        entry_list.search_entry.clone().connect_search_changed(move |search| {
            let query = search.text().to_lowercase();
            let state = state.borrow();
            let show_hidden = entry_list_for_search.show_hidden_switch.is_active();

            if query.is_empty() {
                entry_list_for_search.populate(&state.entries, show_hidden);
            } else {
                let filtered: Vec<EntryInfo> = state
                    .entries
                    .iter()
                    .filter(|e| {
                        e.name.to_lowercase().contains(&query)
                            || e.id.to_lowercase().contains(&query)
                    })
                    .cloned()
                    .collect();
                entry_list_for_search.populate(&filtered, show_hidden);
            }
        });
    }

    // Show hidden toggle handler
    {
        let state = Rc::clone(&state);
        let entry_list_for_hidden = entry_list.clone();

        entry_list.show_hidden_switch.clone().connect_active_notify(move |switch| {
            let show_hidden = switch.is_active();
            let state = state.borrow();
            let query = entry_list_for_hidden.search_entry.text().to_lowercase();

            if query.is_empty() {
                entry_list_for_hidden.populate(&state.entries, show_hidden);
            } else {
                let filtered: Vec<EntryInfo> = state
                    .entries
                    .iter()
                    .filter(|e| {
                        e.name.to_lowercase().contains(&query)
                            || e.id.to_lowercase().contains(&query)
                    })
                    .cloned()
                    .collect();
                entry_list_for_hidden.populate(&filtered, show_hidden);
            }
        });
    }

    window.set_content(Some(&split_view));
    window
}

fn show_error(window: &adw::ApplicationWindow, message: &str) {
    let dialog = adw::AlertDialog::builder()
        .heading("Error")
        .body(message)
        .build();
    dialog.add_response("ok", "OK");
    dialog.present(Some(window));
}
