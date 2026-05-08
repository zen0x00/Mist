use gtk4::prelude::*;
use libadwaita as adw;
use adw::prelude::*;

pub fn build_window(app: &adw::Application) {
    let window = adw::ApplicationWindow::new(app);
    window.set_title(Some("Files"));
    window.set_default_size(1200, 750);
    window.present();
}
