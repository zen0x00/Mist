use gtk4::prelude::*;
use gtk4::{Box as GtkBox, Button, Label, ListBox, ListBoxRow, Orientation, ResponseType, ScrolledWindow};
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
            let entry_widget = gtk4::Entry::new();
            entry_widget.set_text(&name);
            let dialog = gtk4::Dialog::new();
            dialog.set_title(Some("Rename"));
            dialog.set_modal(true);
            let content = dialog.content_area();
            content.set_margin_start(12);
            content.set_margin_end(12);
            content.set_margin_top(8);
            content.set_margin_bottom(8);
            content.append(&entry_widget);
            dialog.add_button("Cancel", ResponseType::Cancel);
            dialog.add_button("Rename", ResponseType::Accept);
            let path = path.clone();
            let rt = rt.clone();
            dialog.connect_response(move |dlg, response| {
                if response == ResponseType::Accept {
                    let new_name = entry_widget.text().to_string();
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
                }
                dlg.close();
            });
            dialog.present();
        });
    }

    popover.popup();
}

async fn confirm_delete_simple(name: &str, permanent: bool) -> bool {
    let (tx, rx) = async_channel::bounded::<bool>(1);

    let msg = if permanent {
        format!("Permanently delete \"{}\"? This cannot be undone.", name)
    } else {
        format!("Move \"{}\" to Trash?", name)
    };

    let dialog = gtk4::MessageDialog::new(
        gtk4::Window::NONE,
        gtk4::DialogFlags::MODAL,
        gtk4::MessageType::Warning,
        gtk4::ButtonsType::None,
        &msg,
    );

    dialog.add_button("Cancel", gtk4::ResponseType::Cancel);
    let del_label = if permanent { "Delete Permanently" } else { "Move to Trash" };
    let del_btn = dialog.add_button(del_label, gtk4::ResponseType::Accept);
    del_btn.add_css_class("destructive-action");

    dialog.connect_response(move |dlg, response| {
        let _ = tx.try_send(response == gtk4::ResponseType::Accept);
        dlg.close();
    });

    dialog.present();
    rx.recv().await.unwrap_or(false)
}
