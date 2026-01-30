mod desktop_entry;
mod sources;
mod widgets;
mod window;

use gtk4::prelude::*;
use libadwaita as adw;

const APP_ID: &str = "io.github.gtk-desktop-entry-editor";

fn main() -> gtk4::glib::ExitCode {
    adw::init().expect("Failed to initialize libadwaita");

    let app = adw::Application::builder()
        .application_id(APP_ID)
        .flags(gtk4::gio::ApplicationFlags::empty())
        .build();

    app.connect_activate(|app| {
        if let Some(window) = app.active_window() {
            window.present();
            return;
        }

        let window = window::build_window(app);
        window.present();
    });

    app.run()
}
