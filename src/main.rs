use gtk4::prelude::*;
use libadwaita as adw;
use std::sync::Arc;
use tokio::runtime::Runtime;

// Hyprland blur: add to hyprland.conf:
//   windowrulev2 = blur, class:^(app.mist.Mist)$
//   windowrulev2 = opacity 1.0 1.0, class:^(app.mist.Mist)$

fn load_css(config: &mist::config::Config) {
    let display = gdk4::Display::default()
        .expect("GDK display unavailable — is a compositor running?");

    // @define-color is scoped per CssProvider — merge into one provider so
    // glass.css can reference the generated @mist-* named colors.
    let combined = format!("{}\n{}", config.generate_css(), include_str!("style/glass.css"));
    let provider = gtk4::CssProvider::new();
    provider.load_from_string(&combined);
    gtk4::style_context_add_provider_for_display(
        &display,
        &provider,
        gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
}

fn main() {
    tracing_subscriber::fmt::init();

    let config = Arc::new(mist::config::Config::load());
    let rt = Arc::new(Runtime::new().expect("tokio runtime"));

    let application = adw::Application::new(
        Some("app.mist.Mist"),
        gio::ApplicationFlags::FLAGS_NONE,
    );

    {
        let rt = rt.clone();
        let config = config.clone();
        application.connect_activate(move |app| {
            load_css(&config);
            mist::ui::window::build_window(app, rt.clone());
        });
    }

    application.run();
}
