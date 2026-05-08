use gtk4::prelude::*;
use libadwaita as adw;
use adw::prelude::*;

fn main() {
    tracing_subscriber::fmt::init();

    let application = adw::Application::new(
        Some("com.filesapp.Files"),
        gio::ApplicationFlags::FLAGS_NONE,
    );

    application.connect_activate(|app| {
        files_app::ui::window::build_window(app);
    });

    application.run();
}
