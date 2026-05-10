use gtk4::prelude::*;
use gtk4::{Box as GtkBox, Label, ListBox, ListBoxRow, Orientation, ScrolledWindow, Separator};
use std::path::PathBuf;
use crate::app::State;
use crate::bookmarks;

pub struct SidebarSignals {
    pub navigate: async_channel::Receiver<PathBuf>,
}

pub fn build_sidebar(state: State) -> (GtkBox, SidebarSignals) {
    let sidebar = GtkBox::new(Orientation::Vertical, 0);
    sidebar.add_css_class("sidebar");
    sidebar.set_width_request(180);

    let scroll = ScrolledWindow::new();
    scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    scroll.set_vexpand(true);

    let list = ListBox::new();
    list.set_selection_mode(gtk4::SelectionMode::Single);

    let (tx, rx) = async_channel::bounded::<PathBuf>(8);

    // Places section
    append_section_header(&list, "PLACES");

    let places = vec![
        ("🏠", "Home", home_dir()),
        ("🖥️", "Desktop", xdg_dir("DESKTOP", "Desktop")),
        ("📥", "Downloads", xdg_dir("DOWNLOAD", "Downloads")),
        ("📄", "Documents", xdg_dir("DOCUMENTS", "Documents")),
    ];

    for (icon, name, path) in places {
        let row = make_sidebar_row(icon, name);
        list.append(&row);
        let tx = tx.clone();
        let path = path.clone();
        let gesture = gtk4::GestureClick::new();
        gesture.connect_released(move |_, _, _, _| {
            let _ = tx.try_send(path.clone());
        });
        row.add_controller(gesture);
    }

    // Bookmarks section
    let bms = bookmarks::load_bookmarks();
    if !bms.is_empty() {
        list.append(&make_separator());
        append_section_header(&list, "BOOKMARKS");
        for bm in bms {
            let label = bm.label.clone().unwrap_or_else(|| {
                bm.path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default()
            });
            let row = make_sidebar_row("⭐", &label);
            list.append(&row);
            let tx = tx.clone();
            let path = bm.path.clone();
            let gesture = gtk4::GestureClick::new();
            gesture.connect_released(move |_, _, _, _| {
                let _ = tx.try_send(path.clone());
            });
            row.add_controller(gesture);
        }
    }

    // Devices section via GVolumeMonitor
    {
        let volume_monitor = gio::VolumeMonitor::get();
        let mounts = volume_monitor.mounts();
        if !mounts.is_empty() {
            list.append(&make_separator());
            append_section_header(&list, "DEVICES");
            for mount in mounts {
                let root = mount.root();
                if let Some(path) = root.path() {
                    let name = mount.name().to_string();
                    let row = make_sidebar_row("💾", &name);
                    list.append(&row);
                    let tx = tx.clone();
                    let path = path.to_path_buf();
                    let gesture = gtk4::GestureClick::new();
                    gesture.connect_released(move |_, _, _, _| {
                        let _ = tx.try_send(path.clone());
                    });
                    row.add_controller(gesture);
                }
            }
        }
    }

    // suppress unused warning
    let _ = state;

    scroll.set_child(Some(&list));
    sidebar.append(&scroll);

    (sidebar, SidebarSignals { navigate: rx })
}

fn make_sidebar_row(icon: &str, name: &str) -> ListBoxRow {
    let row = ListBoxRow::new();
    let row_box = GtkBox::new(Orientation::Horizontal, 8);
    row_box.set_margin_start(10);
    row_box.set_margin_end(10);
    row_box.set_margin_top(5);
    row_box.set_margin_bottom(5);
    let icon_lbl = Label::new(Some(icon));
    let name_lbl = Label::new(Some(name));
    name_lbl.set_halign(gtk4::Align::Start);
    name_lbl.set_hexpand(true);
    row_box.append(&icon_lbl);
    row_box.append(&name_lbl);
    row.set_child(Some(&row_box));
    row
}

fn append_section_header(list: &ListBox, title: &str) {
    let row = ListBoxRow::new();
    row.set_selectable(false);
    let lbl = Label::new(Some(title));
    lbl.set_halign(gtk4::Align::Start);
    lbl.set_margin_start(10);
    lbl.set_margin_top(8);
    lbl.set_margin_bottom(2);
    lbl.add_css_class("caption");
    row.set_child(Some(&lbl));
    list.append(&row);
}

fn make_separator() -> ListBoxRow {
    let row = ListBoxRow::new();
    row.set_selectable(false);
    let sep = Separator::new(Orientation::Horizontal);
    sep.set_margin_top(4);
    sep.set_margin_bottom(4);
    row.set_child(Some(&sep));
    row
}

fn home_dir() -> PathBuf {
    std::env::var("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/"))
}

fn xdg_dir(env_var: &str, fallback: &str) -> PathBuf {
    std::env::var(format!("XDG_{}_DIR", env_var))
        .map(PathBuf::from)
        .unwrap_or_else(|_| home_dir().join(fallback))
}
