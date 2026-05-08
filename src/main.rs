use gtk4::prelude::*;
use libadwaita as adw;
use adw::prelude::*;

// Hyprland blur: add to hyprland.conf:
//   windowrulev2 = blur, class:^(com.filesapp.Files)$
//   windowrulev2 = opacity 1.0 1.0, class:^(com.filesapp.Files)$

fn load_css() {
    let provider = gtk4::CssProvider::new();
    provider.load_from_string(include_str!("style/glass.css"));
    gtk4::style_context_add_provider_for_display(
        &gdk4::Display::default().expect("no display"),
        &provider,
        gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
}

fn main() {
    tracing_subscriber::fmt::init();

    let application = adw::Application::new(
        Some("com.filesapp.Files"),
        gio::ApplicationFlags::FLAGS_NONE,
    );

    application.connect_activate(|app| {
        load_css();
        files_app::ui::window::build_window(app);
    });

    application.run();
}
