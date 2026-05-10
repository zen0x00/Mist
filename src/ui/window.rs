use gtk4::prelude::*;
use gtk4::{Box as GtkBox, Label, Orientation};
use libadwaita as adw;
use adw::prelude::*;
use std::rc::Rc;
use std::cell::RefCell;
use std::sync::Arc;
use tokio::runtime::Runtime;
use glib;
use crate::app::{AppState, State};

pub fn build_window(app: &adw::Application, rt: Arc<Runtime>) {
    let state: State = Rc::new(RefCell::new(AppState::new()));

    let window = adw::ApplicationWindow::new(app);
    window.set_title(Some("Mist"));
    window.set_default_size(1200, 750);

    let root = GtkBox::new(Orientation::Vertical, 0);

    // Build toolbar
    let toolbar_widgets = super::toolbar::build_toolbar(state.clone());
    root.append(&toolbar_widgets.bar);

    // Body
    let body = GtkBox::new(Orientation::Horizontal, 0);
    body.set_vexpand(true);

    let (sidebar, sidebar_signals) = super::sidebar::build_sidebar(state.clone());
    body.append(&sidebar);

    let miller_widget = super::miller::build_miller(state.clone(), rt.clone());
    miller_widget.scroll.set_hexpand(true);
    body.append(&miller_widget.scroll);

    root.append(&body);

    // Wire sidebar → miller navigation
    {
        let state = state.clone();
        let miller_state_ref = miller_widget.miller_state.clone();
        let rt = rt.clone();
        glib::spawn_future_local(async move {
            while let Ok(path) = sidebar_signals.navigate.recv().await {
                state.borrow_mut().navigate(path.clone());
                super::miller::load_column(
                    miller_state_ref.clone(),
                    state.clone(),
                    rt.clone(),
                    path,
                    0,
                );
            }
        });
    }

    let status_bar = Label::new(Some("Ready"));
    status_bar.add_css_class("status-bar");
    status_bar.set_halign(gtk4::Align::Start);
    root.append(&status_bar);

    window.set_content(Some(&root));

    // Wire back button
    {
        let state = state.clone();
        let miller_state = miller_widget.miller_state.clone();
        let rt = rt.clone();
        let back_btn = toolbar_widgets.back_btn.clone();
        let fwd_btn = toolbar_widgets.fwd_btn.clone();
        let breadcrumb = toolbar_widgets.breadcrumb.clone();

        toolbar_widgets.back_btn.connect_clicked(move |_| {
            let new_path = state.borrow_mut().go_back();
            if let Some(path) = new_path {
                breadcrumb.set_text(&path.to_string_lossy());
                back_btn.set_sensitive(state.borrow().can_go_back());
                fwd_btn.set_sensitive(state.borrow().can_go_forward());
                super::miller::load_column(
                    miller_state.clone(),
                    state.clone(),
                    rt.clone(),
                    path,
                    0,
                );
            }
        });
    }

    // Wire forward button
    {
        let state = state.clone();
        let miller_state = miller_widget.miller_state.clone();
        let rt = rt.clone();
        let back_btn = toolbar_widgets.back_btn.clone();
        let fwd_btn = toolbar_widgets.fwd_btn.clone();
        let breadcrumb = toolbar_widgets.breadcrumb.clone();

        toolbar_widgets.fwd_btn.connect_clicked(move |_| {
            let new_path = state.borrow_mut().go_forward();
            if let Some(path) = new_path {
                breadcrumb.set_text(&path.to_string_lossy());
                back_btn.set_sensitive(state.borrow().can_go_back());
                fwd_btn.set_sensitive(state.borrow().can_go_forward());
                super::miller::load_column(
                    miller_state.clone(),
                    state.clone(),
                    rt.clone(),
                    path,
                    0,
                );
            }
        });
    }

    {
        let state = state.clone();
        let miller_state = miller_widget.miller_state.clone();
        let rt = rt.clone();

        toolbar_widgets.search_entry.connect_activate(move |entry| {
            let query = entry.text().to_string();
            if query.is_empty() { return; }
            let root_path = state.borrow().current_path.clone();
            let (tx, rx) = async_channel::bounded::<Vec<crate::fs::FileEntry>>(1);
            rt.spawn(async move {
                let results = crate::fs::search::search(root_path, query).await;
                let _ = tx.send(results).await;
            });
            let ms = miller_state.clone();
            let st = state.clone();
            let rt2 = rt.clone();
            glib::spawn_future_local(async move {
                if let Ok(results) = rx.recv().await {
                    let mut ms_borrow = ms.borrow_mut();
                    while let Some(col) = ms_borrow.columns.pop() {
                        ms_borrow.columns_box.remove(&col);
                    }
                    drop(ms_borrow);
                    let col = super::miller::column::build_column(
                        results,
                        st,
                        ms.clone(),
                        rt2,
                        0,
                    );
                    let mut ms_borrow = ms.borrow_mut();
                    ms_borrow.columns_box.append(&col);
                    ms_borrow.columns.push(col);
                }
            });
        });
    }

    // Ctrl+H — toggle hidden files
    {
        let state = state.clone();
        let miller_state_ref = miller_widget.miller_state.clone();
        let rt = rt.clone();
        let controller = gtk4::EventControllerKey::new();
        controller.connect_key_pressed(move |_, key, _, mods| {
            if key == gdk4::Key::h && mods == gdk4::ModifierType::CONTROL_MASK {
                let path = state.borrow().current_path.clone();
                state.borrow_mut().toggle_hidden();
                super::miller::load_column(
                    miller_state_ref.clone(),
                    state.clone(),
                    rt.clone(),
                    path,
                    0,
                );
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        window.add_controller(controller);
    }

    window.present();
}
