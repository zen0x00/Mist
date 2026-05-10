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

    // Inject theme variables first (lower priority) so glass.css can override
    let theme_provider = gtk4::CssProvider::new();
    theme_provider.load_from_string(&config.generate_css());
    gtk4::style_context_add_provider_for_display(
        &display,
        &theme_provider,
        gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION - 1,
    );

    // Load static glass.css (references @mist-* colors and --mist-* vars)
    let glass_provider = gtk4::CssProvider::new();
    glass_provider.load_from_string(include_str!("style/glass.css"));
    gtk4::style_context_add_provider_for_display(
        &display,
        &glass_provider,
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
