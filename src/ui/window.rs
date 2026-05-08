use gtk4::prelude::*;
use gtk4::{Box as GtkBox, Label, Orientation};
use libadwaita as adw;
use adw::prelude::*;
use std::rc::Rc;
use std::cell::RefCell;
use std::sync::Arc;
use tokio::runtime::Runtime;
use crate::app::{AppState, State};

pub fn build_window(app: &adw::Application, rt: Arc<Runtime>) {
    let state: State = Rc::new(RefCell::new(AppState::new()));

    let window = adw::ApplicationWindow::new(app);
    window.set_title(Some("Files"));
    window.set_default_size(1200, 750);

    // Root vertical box: toolbar + body + status bar
    let root = GtkBox::new(Orientation::Vertical, 0);

    // Toolbar
    let toolbar = super::toolbar::build_toolbar(state.clone());
    root.append(&toolbar);

    // Body: sidebar + miller columns
    let body = GtkBox::new(Orientation::Horizontal, 0);
    body.set_vexpand(true);

    let sidebar = super::sidebar::build_sidebar(state.clone());
    body.append(&sidebar);

    let miller_widget = super::miller::build_miller(state.clone(), rt.clone());
    miller_widget.scroll.set_hexpand(true);
    body.append(&miller_widget.scroll);

    root.append(&body);

    // Status bar
    let status_bar = Label::new(Some("Ready"));
    status_bar.add_css_class("status-bar");
    status_bar.set_halign(gtk4::Align::Start);
    root.append(&status_bar);

    window.set_content(Some(&root));
    window.present();
}
