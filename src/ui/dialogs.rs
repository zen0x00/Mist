use gtk4::prelude::*;
use gtk4::{Box as GtkBox, Button, Entry, Label, Orientation, Window};
use libadwaita as adw;
use adw::prelude::*;
use std::path::PathBuf;
use crate::fs::FileEntry;

/// Shows a rename dialog. Returns the new name if confirmed, None if cancelled.
pub async fn show_rename_dialog(
    parent: &impl IsA<Window>,
    current_name: &str,
) -> Option<String> {
    let (tx, rx) = async_channel::bounded::<Option<String>>(1);

    let dialog = input_window("Rename", Some(parent), 320);
    let content = dialog_content_box();
    dialog.set_child(Some(&content));

    let lbl = Label::new(Some("New name:"));
    lbl.set_halign(gtk4::Align::Start);
    content.append(&lbl);

    let entry = Entry::new();
    entry.set_text(current_name);
    entry.select_region(0, -1);
    content.append(&entry);

    let btn_row = button_row();
    content.append(&btn_row);

    let cancel_btn = Button::with_label("Cancel");
    let accept_btn = Button::with_label("Rename");
    accept_btn.add_css_class("suggested-action");
    btn_row.append(&cancel_btn);
    btn_row.append(&accept_btn);

    {
        let dialog = dialog.clone();
        let tx = tx.clone();
        cancel_btn.connect_clicked(move |_| {
            let _ = tx.try_send(None);
            dialog.close();
        });
    }
    {
        let dialog = dialog.clone();
        let tx = tx.clone();
        let entry = entry.clone();
        accept_btn.connect_clicked(move |_| {
            let text = entry.text().to_string();
            let _ = tx.try_send(if text.is_empty() { None } else { Some(text) });
            dialog.close();
        });
    }
    {
        let dialog = dialog.clone();
        let tx = tx.clone();
        entry.connect_activate(move |e| {
            let text = e.text().to_string();
            let _ = tx.try_send(if text.is_empty() { None } else { Some(text) });
            dialog.close();
        });
    }

    dialog.present();
    rx.recv().await.ok().flatten()
}

/// Shows a new folder dialog. Returns folder name if confirmed.
pub async fn show_new_folder_dialog(parent: &impl IsA<Window>) -> Option<String> {
    let (tx, rx) = async_channel::bounded::<Option<String>>(1);

    let dialog = input_window("New Folder", Some(parent), 320);
    let content = dialog_content_box();
    dialog.set_child(Some(&content));

    let lbl = Label::new(Some("Folder name:"));
    lbl.set_halign(gtk4::Align::Start);
    content.append(&lbl);

    let entry = Entry::new();
    entry.set_text("New Folder");
    entry.select_region(0, -1);
    content.append(&entry);

    let btn_row = button_row();
    content.append(&btn_row);

    let cancel_btn = Button::with_label("Cancel");
    let accept_btn = Button::with_label("Create");
    accept_btn.add_css_class("suggested-action");
    btn_row.append(&cancel_btn);
    btn_row.append(&accept_btn);

    {
        let dialog = dialog.clone();
        let tx = tx.clone();
        cancel_btn.connect_clicked(move |_| {
            let _ = tx.try_send(None);
            dialog.close();
        });
    }
    {
        let dialog = dialog.clone();
        let tx = tx.clone();
        let entry = entry.clone();
        accept_btn.connect_clicked(move |_| {
            let text = entry.text().to_string();
            let _ = tx.try_send(if text.is_empty() { None } else { Some(text) });
            dialog.close();
        });
    }
    {
        let dialog = dialog.clone();
        let tx = tx.clone();
        entry.connect_activate(move |e| {
            let text = e.text().to_string();
            let _ = tx.try_send(if text.is_empty() { None } else { Some(text) });
            dialog.close();
        });
    }

    dialog.present();
    rx.recv().await.ok().flatten()
}

/// Confirms delete. Returns true if user confirmed.
pub async fn confirm_delete(
    parent: &impl IsA<gtk4::Widget>,
    name: &str,
    permanent: bool,
) -> bool {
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
    alert.present(Some(parent));
    rx.recv().await.unwrap_or(false)
}

pub struct BulkRenameResult {
    pub original: PathBuf,
    pub new_name: String,
}

pub async fn show_bulk_rename_dialog(
    parent: &impl IsA<Window>,
    entries: Vec<FileEntry>,
) -> Vec<BulkRenameResult> {
    let (tx, rx) = async_channel::bounded::<Vec<BulkRenameResult>>(1);

    let dialog = input_window("Bulk Rename", Some(parent), 600);
    dialog.set_default_size(600, 440);
    let content = dialog_content_box();
    dialog.set_child(Some(&content));

    let pattern_row = GtkBox::new(Orientation::Horizontal, 8);
    pattern_row.append(&Label::new(Some("Pattern:")));
    let pattern_entry = Entry::new();
    pattern_entry.set_hexpand(true);
    pattern_row.append(&pattern_entry);
    content.append(&pattern_row);

    let replace_row = GtkBox::new(Orientation::Horizontal, 8);
    replace_row.append(&Label::new(Some("Replace with:")));
    let replace_entry = Entry::new();
    replace_entry.set_hexpand(true);
    replace_row.append(&replace_entry);
    content.append(&replace_row);

    let list_store = gtk4::StringList::new(&[]);
    for e in &entries {
        list_store.append(&e.name);
    }
    let factory = gtk4::SignalListItemFactory::new();
    factory.connect_setup(|_, item| {
        let item = item.downcast_ref::<gtk4::ListItem>().unwrap();
        item.set_child(Some(&Label::new(None)));
    });
    factory.connect_bind(|_, item| {
        let item = item.downcast_ref::<gtk4::ListItem>().unwrap();
        let label = item.child().unwrap().downcast::<Label>().unwrap();
        let string_obj = item.item().unwrap().downcast::<gtk4::StringObject>().unwrap();
        label.set_text(&string_obj.string());
    });
    let list_view = gtk4::ListView::new(
        Some(gtk4::SingleSelection::new(Some(list_store))),
        Some(factory),
    );
    let scroll = gtk4::ScrolledWindow::new();
    scroll.set_min_content_height(200);
    scroll.set_vexpand(true);
    scroll.set_child(Some(&list_view));
    content.append(&scroll);

    let btn_row = button_row();
    content.append(&btn_row);

    let cancel_btn = Button::with_label("Cancel");
    let apply_btn = Button::with_label("Apply");
    apply_btn.add_css_class("suggested-action");
    btn_row.append(&cancel_btn);
    btn_row.append(&apply_btn);

    {
        let dialog = dialog.clone();
        let tx = tx.clone();
        cancel_btn.connect_clicked(move |_| {
            let _ = tx.try_send(Vec::new());
            dialog.close();
        });
    }
    {
        let dialog = dialog.clone();
        let entries = entries.clone();
        apply_btn.connect_clicked(move |_| {
            let pattern = pattern_entry.text().to_string();
            let replacement = replace_entry.text().to_string();
            let results = entries.iter().map(|e| {
                let new_name = if pattern.is_empty() {
                    e.name.clone()
                } else {
                    e.name.replace(&pattern, &replacement)
                };
                BulkRenameResult { original: e.path.clone(), new_name }
            }).collect();
            let _ = tx.try_send(results);
            dialog.close();
        });
    }

    dialog.present();
    rx.recv().await.unwrap_or_default()
}

fn input_window(title: &str, parent: Option<&impl IsA<Window>>, width: i32) -> gtk4::Window {
    let win = gtk4::Window::new();
    win.set_title(Some(title));
    win.set_modal(true);
    win.set_default_size(width, -1);
    if let Some(p) = parent {
        win.set_transient_for(Some(p));
    }
    win
}

fn dialog_content_box() -> GtkBox {
    let b = GtkBox::new(Orientation::Vertical, 10);
    b.set_margin_start(16);
    b.set_margin_end(16);
    b.set_margin_top(12);
    b.set_margin_bottom(12);
    b
}

fn button_row() -> GtkBox {
    let row = GtkBox::new(Orientation::Horizontal, 8);
    row.set_halign(gtk4::Align::End);
    row.set_margin_top(4);
    row
}
