use gtk4::prelude::*;
use gtk4::{Box as GtkBox, Button, Label, ListBox, ListBoxRow, Orientation, ScrolledWindow};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use tokio::runtime::Runtime;
use glib;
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

    let scroll = ScrolledWindow::new();
    scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    scroll.set_vexpand(true);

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

        {
            let entry_clone = entry.clone();
            let rt_clone = rt.clone();
            let right_click = gtk4::GestureClick::new();
            right_click.set_button(3); // right mouse button
            let row_ref = row.clone();
            right_click.connect_released(move |_, _, _, _| {
                show_context_menu(&entry_clone, &row_ref, &rt_clone);
            });
            row.add_controller(right_click);
        }

        list.append(&row);
    }

    {
        let entries = entries.clone();
        let app_state = app_state.clone();
        let miller_state = miller_state.clone();
        let rt = rt.clone();

        list.connect_row_selected(move |_, row| {
            let row = match row { Some(r) => r, None => return };
            let index = row.index() as usize;
            if let Some(entry) = entries.get(index) {
                app_state.borrow_mut().navigate(entry.path.clone());
                // Check if file is a supported archive
                let ext = entry.path.extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_lowercase();
                if matches!(ext.as_str(), "zip") {
                    let path = entry.path.clone();
                    let (tx, rx) = async_channel::bounded(1);
                    rt.spawn(async move {
                        let result = crate::fs::archives::list_archive(&path)
                            .await
                            .map_err(|e| e.to_string());
                        let _ = tx.send(result).await;
                    });
                    let ms = miller_state.clone();
                    let state = app_state.clone();
                    let rt2 = rt.clone();
                    let d = depth;
                    glib::spawn_future_local(async move {
                        if let Ok(Ok(entries)) = rx.recv().await {
                            let mut ms_mut = ms.borrow_mut();
                            while ms_mut.columns.len() > d + 1 {
                                if let Some(col) = ms_mut.columns.pop() {
                                    ms_mut.columns_box.remove(&col);
                                }
                            }
                            drop(ms_mut);
                            let col = build_column(entries, state, ms.clone(), rt2, d + 1);
                            let mut ms_mut = ms.borrow_mut();
                            ms_mut.columns_box.append(&col);
                            ms_mut.columns.push(col);
                        }
                    });
                    return;
                }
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
                    let preview_box = super::preview::build_preview(entry, rt.clone());
                    let mut ms = miller_state.borrow_mut();
                    // Remove any columns beyond current depth (old previews or sub-dirs)
                    while ms.columns.len() > depth + 1 {
                        if let Some(col) = ms.columns.pop() {
                            ms.columns_box.remove(&col);
                        }
                    }
                    // Add preview at depth+1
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

fn show_context_menu(
    entry: &FileEntry,
    row_widget: &gtk4::ListBoxRow,
    rt: &Arc<Runtime>,
) {
    let popover = gtk4::Popover::new();
    popover.set_parent(row_widget);

    let vbox = GtkBox::new(Orientation::Vertical, 2);
    vbox.set_margin_start(4);
    vbox.set_margin_end(4);
    vbox.set_margin_top(4);
    vbox.set_margin_bottom(4);

    let trash_btn = Button::with_label("Move to Trash");
    let delete_btn = Button::with_label("Delete Permanently");
    delete_btn.add_css_class("destructive-action");
    let rename_btn = Button::with_label("Rename");

    vbox.append(&rename_btn);
    vbox.append(&trash_btn);
    vbox.append(&delete_btn);
    popover.set_child(Some(&vbox));

    // Wire Trash
    {
        let path = entry.path.clone();
        let name = entry.name.clone();
        let rt = rt.clone();
        let popover_clone = popover.clone();
        trash_btn.connect_clicked(move |_| {
            popover_clone.popdown();
            let path = path.clone();
            let name = name.clone();
            let rt = rt.clone();
            glib::spawn_future_local(async move {
                let confirmed = confirm_delete_simple(&name, false).await;
                if confirmed {
                    rt.spawn(async move {
                        if let Err(e) = crate::fs::ops::trash(&path).await {
                            tracing::warn!("Trash failed: {}", e);
                        }
                    });
                }
            });
        });
    }

    // Wire Delete Permanently
    {
        let path = entry.path.clone();
        let name = entry.name.clone();
        let rt = rt.clone();
        let popover_clone = popover.clone();
        delete_btn.connect_clicked(move |_| {
            popover_clone.popdown();
            let path = path.clone();
            let name = name.clone();
            let rt = rt.clone();
            glib::spawn_future_local(async move {
                let confirmed = confirm_delete_simple(&name, true).await;
                if confirmed {
                    rt.spawn(async move {
                        if let Err(e) = crate::fs::ops::delete_permanently(&path).await {
                            tracing::warn!("Delete permanently failed: {}", e);
                        }
                    });
                }
            });
        });
    }

    // Wire Rename (inline dialog)
    {
        let path = entry.path.clone();
        let name = entry.name.clone();
        let rt = rt.clone();
        let popover_clone = popover.clone();
        rename_btn.connect_clicked(move |_| {
            popover_clone.popdown();

            let win = gtk4::Window::new();
            win.set_title(Some("Rename"));
            win.set_modal(true);
            win.set_default_size(320, -1);

            let vbox = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
            vbox.set_margin_start(16);
            vbox.set_margin_end(16);
            vbox.set_margin_top(12);
            vbox.set_margin_bottom(12);
            win.set_child(Some(&vbox));

            let entry_widget = gtk4::Entry::new();
            entry_widget.set_text(&name);
            entry_widget.select_region(0, -1);
            vbox.append(&entry_widget);

            let btn_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
            btn_row.set_halign(gtk4::Align::End);
            let cancel_btn = Button::with_label("Cancel");
            let rename_accept_btn = Button::with_label("Rename");
            rename_accept_btn.add_css_class("suggested-action");
            btn_row.append(&cancel_btn);
            btn_row.append(&rename_accept_btn);
            vbox.append(&btn_row);

            let path = path.clone();
            let rt = rt.clone();

            {
                let win = win.clone();
                cancel_btn.connect_clicked(move |_| { win.close(); });
            }
            {
                let win = win.clone();
                let entry_widget2 = entry_widget.clone();
                let path2 = path.clone();
                let rt2 = rt.clone();
                rename_accept_btn.connect_clicked(move |_| {
                    let new_name = entry_widget2.text().to_string();
                    if !new_name.is_empty() {
                        let dst = path2.parent()
                            .unwrap_or(std::path::Path::new("/"))
                            .join(&new_name);
                        let src = path2.clone();
                        rt2.spawn(async move {
                            if let Err(e) = crate::fs::ops::rename(&src, &dst).await {
                                tracing::warn!("Rename failed: {}", e);
                            }
                        });
                    }
                    win.close();
                });
            }
            {
                let win = win.clone();
                entry_widget.connect_activate(move |e| {
                    let new_name = e.text().to_string();
                    if !new_name.is_empty() {
                        let dst = path.parent()
                            .unwrap_or(std::path::Path::new("/"))
                            .join(&new_name);
                        let src = path.clone();
                        rt.spawn(async move {
                            if let Err(e) = crate::fs::ops::rename(&src, &dst).await {
                                tracing::warn!("Rename failed: {}", e);
                            }
                        });
                    }
                    win.close();
                });
            }

            win.present();
        });
    }

    popover.popup();
}

async fn confirm_delete_simple(name: &str, permanent: bool) -> bool {
    use libadwaita as adw;
    use adw::prelude::*;

    let heading = if permanent { "Delete Permanently?" } else { "Move to Trash?" };
    let body = if permanent {
        format!("\"{}\" will be permanently deleted and cannot be recovered.", name)
    } else {
        format!("\"{}\" will be moved to the Trash.", name)
    };
    let action_label = if permanent { "Delete" } else { "Move to Trash" };

    let alert = adw::AlertDialog::builder()
        .heading(heading)
        .body(body)
        .build();
    alert.add_response("cancel", "Cancel");
    alert.add_response("confirm", action_label);
    alert.set_response_appearance("confirm", adw::ResponseAppearance::Destructive);
    alert.set_default_response(Some("cancel"));
    alert.set_close_response("cancel");

    let (tx, rx) = async_channel::bounded::<bool>(1);
    alert.connect_response(None, move |_, response| {
        let _ = tx.try_send(response == "confirm");
    });
    alert.present(gtk4::Widget::NONE);
    rx.recv().await.unwrap_or(false)
}
