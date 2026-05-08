use gtk4::prelude::*;
use gtk4::{Box as GtkBox, Label, ListBox, ListBoxRow, Orientation, ScrolledWindow};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use tokio::runtime::Runtime;
use crate::app::State;
use crate::fs::FileEntry;
use super::MillerState;

pub fn build_column(
    entries: Vec<FileEntry>,
    app_state: State,
    miller_state: Rc<RefCell<MillerState>>,
    rt: Arc<Runtime>,
    depth: usize,
) -> GtkBox {
    let col_box = GtkBox::new(Orientation::Vertical, 0);
    col_box.add_css_class("miller-column");
    col_box.set_size_request(220, -1);

    let scroll = ScrolledWindow::new();
    scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    scroll.set_vexpand(true);
    scroll.set_min_content_width(220);
    scroll.set_max_content_width(220);

    let list = ListBox::new();
    list.set_selection_mode(gtk4::SelectionMode::Single);

    let entries = Rc::new(entries);

    for entry in entries.iter() {
        let row = ListBoxRow::new();
        row.add_css_class("file-row");

        let row_box = GtkBox::new(Orientation::Horizontal, 6);
        row_box.set_margin_start(8);
        row_box.set_margin_end(8);
        row_box.set_margin_top(4);
        row_box.set_margin_bottom(4);

        let icon_str = if entry.is_broken_symlink {
            "⚠"
        } else if entry.is_dir {
            "📁"
        } else {
            "📄"
        };
        let icon = Label::new(Some(icon_str));

        let name = Label::new(Some(&entry.name));
        name.set_halign(gtk4::Align::Start);
        name.set_hexpand(true);
        name.set_ellipsize(gtk4::pango::EllipsizeMode::End);

        row_box.append(&icon);
        row_box.append(&name);

        if entry.is_dir {
            let arrow = Label::new(Some("›"));
            row_box.append(&arrow);
        }

        row.set_child(Some(&row_box));
        list.append(&row);
    }

    {
        let entries = entries.clone();
        let app_state = app_state.clone();
        let miller_state = miller_state.clone();
        let rt = rt.clone();

        list.connect_row_activated(move |_, row| {
            let index = row.index() as usize;
            if let Some(entry) = entries.get(index) {
                app_state.borrow_mut().navigate(entry.path.clone());
                if entry.is_dir {
                    super::load_column(
                        miller_state.clone(),
                        app_state.clone(),
                        rt.clone(),
                        entry.path.clone(),
                        depth + 1,
                    );
                } else {
                    // File selected: show preview as next column
                    let preview_box = super::preview::build_preview(entry);
                    let mut ms = miller_state.borrow_mut();
                    // Remove columns past current depth
                    while ms.columns.len() > depth + 1 {
                        if let Some(col) = ms.columns.pop() {
                            ms.columns_box.remove(&col);
                        }
                    }
                    // Remove existing preview at depth+1 if any
                    if ms.columns.len() == depth + 1 {
                        if let Some(old) = ms.columns.pop() {
                            ms.columns_box.remove(&old);
                        }
                    }
                    // Add preview
                    ms.columns_box.append(&preview_box);
                    ms.columns.push(preview_box);
                }
            }
        });
    }

    scroll.set_child(Some(&list));
    col_box.append(&scroll);
    col_box
}
