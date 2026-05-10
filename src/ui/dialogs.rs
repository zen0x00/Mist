use gtk4::prelude::*;
use gtk4::{Entry, Label, MessageDialog, ResponseType, Window};
use std::path::PathBuf;
use crate::fs::FileEntry;

/// Shows a rename dialog. Returns the new name if confirmed, None if cancelled.
pub async fn show_rename_dialog(
    parent: &impl IsA<Window>,
    current_name: &str,
) -> Option<String> {
    let (tx, rx) = async_channel::bounded::<Option<String>>(1);

    let dialog = gtk4::Dialog::new();
    dialog.set_title(Some("Rename"));
    dialog.set_transient_for(Some(parent));
    dialog.set_modal(true);

    let content = dialog.content_area();
    content.set_spacing(8);
    content.set_margin_start(16);
    content.set_margin_end(16);
    content.set_margin_top(12);
    content.set_margin_bottom(12);

    let lbl = Label::new(Some("New name:"));
    lbl.set_halign(gtk4::Align::Start);
    content.append(&lbl);

    let entry = Entry::new();
    entry.set_text(current_name);
    entry.select_region(0, -1);
    content.append(&entry);

    dialog.add_button("Cancel", ResponseType::Cancel);
    dialog.add_button("Rename", ResponseType::Accept);
    dialog.set_default_response(ResponseType::Accept);

    {
        let entry = entry.clone();
        let tx = tx.clone();
        dialog.connect_response(move |dlg, response| {
            let result = if response == ResponseType::Accept {
                let text = entry.text().to_string();
                if text.is_empty() { None } else { Some(text) }
            } else {
                None
            };
            let _ = tx.try_send(result);
            dlg.close();
        });
    }

    dialog.present();
    rx.recv().await.ok().flatten()
}

/// Shows a new folder dialog. Returns folder name if confirmed.
pub async fn show_new_folder_dialog(parent: &impl IsA<Window>) -> Option<String> {
    let (tx, rx) = async_channel::bounded::<Option<String>>(1);

    let dialog = gtk4::Dialog::new();
    dialog.set_title(Some("New Folder"));
    dialog.set_transient_for(Some(parent));
    dialog.set_modal(true);

    let content = dialog.content_area();
    content.set_spacing(8);
    content.set_margin_start(16);
    content.set_margin_end(16);
    content.set_margin_top(12);
    content.set_margin_bottom(12);

    let lbl = Label::new(Some("Folder name:"));
    lbl.set_halign(gtk4::Align::Start);
    content.append(&lbl);

    let entry = Entry::new();
    entry.set_text("New Folder");
    entry.select_region(0, -1);
    content.append(&entry);

    dialog.add_button("Cancel", ResponseType::Cancel);
    dialog.add_button("Create", ResponseType::Accept);
    dialog.set_default_response(ResponseType::Accept);

    {
        let entry = entry.clone();
        let tx = tx.clone();
        dialog.connect_response(move |dlg, response| {
            let result = if response == ResponseType::Accept {
                let text = entry.text().to_string();
                if text.is_empty() { None } else { Some(text) }
            } else {
                None
            };
            let _ = tx.try_send(result);
            dlg.close();
        });
    }

    dialog.present();
    rx.recv().await.ok().flatten()
}

/// Confirms delete. Returns true if user confirmed.
pub async fn confirm_delete(
    parent: &impl IsA<Window>,
    name: &str,
    permanent: bool,
) -> bool {
    let (tx, rx) = async_channel::bounded::<bool>(1);

    let msg = if permanent {
        format!("Permanently delete \"{}\"? This cannot be undone.", name)
    } else {
        format!("Move \"{}\" to Trash?", name)
    };

    let dialog = MessageDialog::new(
        Some(parent),
        gtk4::DialogFlags::MODAL,
        gtk4::MessageType::Warning,
        gtk4::ButtonsType::None,
        &msg,
    );

    dialog.add_button("Cancel", ResponseType::Cancel);
    let del_label = if permanent { "Delete Permanently" } else { "Move to Trash" };
    let del_btn = dialog.add_button(del_label, ResponseType::Accept);
    del_btn.add_css_class("destructive-action");

    dialog.connect_response(move |dlg, response| {
        let _ = tx.try_send(response == ResponseType::Accept);
        dlg.close();
    });

    dialog.present();
    rx.recv().await.unwrap_or(false)
}

pub struct BulkRenameResult {
    pub original: PathBuf,
    pub new_name: String,
}

pub async fn show_bulk_rename_dialog(
    parent: &impl IsA<gtk4::Window>,
    entries: Vec<FileEntry>,
) -> Vec<BulkRenameResult> {
    let (tx, rx) = async_channel::bounded::<Vec<BulkRenameResult>>(1);

    let dialog = gtk4::Dialog::new();
    dialog.set_title(Some("Bulk Rename"));
    dialog.set_transient_for(Some(parent));
    dialog.set_modal(true);
    dialog.set_default_size(600, 400);

    let content = dialog.content_area();
    content.set_spacing(8);
    content.set_margin_start(16);
    content.set_margin_end(16);
    content.set_margin_top(12);
    content.set_margin_bottom(12);

    // Pattern entry
    let pattern_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    let pattern_lbl = gtk4::Label::new(Some("Pattern (use * for match):"));
    let pattern_entry = gtk4::Entry::new();
    pattern_entry.set_hexpand(true);
    pattern_box.append(&pattern_lbl);
    pattern_box.append(&pattern_entry);
    content.append(&pattern_box);

    let replace_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    let replace_lbl = gtk4::Label::new(Some("Replace with:"));
    let replace_entry = gtk4::Entry::new();
    replace_entry.set_hexpand(true);
    replace_box.append(&replace_lbl);
    replace_box.append(&replace_entry);
    content.append(&replace_box);

    // File list preview
    let list_store = gtk4::StringList::new(&[]);
    for e in &entries {
        list_store.append(&e.name);
    }

    let factory = gtk4::SignalListItemFactory::new();
    factory.connect_setup(|_, item| {
        let item = item.downcast_ref::<gtk4::ListItem>().unwrap();
        item.set_child(Some(&gtk4::Label::new(None)));
    });
    factory.connect_bind(|_, item| {
        let item = item.downcast_ref::<gtk4::ListItem>().unwrap();
        let label = item.child().unwrap().downcast::<gtk4::Label>().unwrap();
        let obj = item.item().unwrap();
        let string_obj = obj.downcast::<gtk4::StringObject>().unwrap();
        label.set_text(&string_obj.string());
    });

    let list_view = gtk4::ListView::new(
        Some(gtk4::SingleSelection::new(Some(list_store))),
        Some(factory),
    );
    let scroll = gtk4::ScrolledWindow::new();
    scroll.set_min_content_height(200);
    scroll.set_child(Some(&list_view));
    content.append(&scroll);

    dialog.add_button("Cancel", gtk4::ResponseType::Cancel);
    dialog.add_button("Apply", gtk4::ResponseType::Accept);
    dialog.set_default_response(gtk4::ResponseType::Accept);

    let entries_clone = entries.clone();
    dialog.connect_response(move |dlg, response| {
        let results = if response == gtk4::ResponseType::Accept {
            let pattern = pattern_entry.text().to_string();
            let replacement = replace_entry.text().to_string();
            entries_clone
                .iter()
                .map(|e| {
                    let new_name = if pattern.is_empty() {
                        e.name.clone()
                    } else {
                        e.name.replace(&pattern, &replacement)
                    };
                    BulkRenameResult {
                        original: e.path.clone(),
                        new_name,
                    }
                })
                .collect()
        } else {
            Vec::new()
        };
        let _ = tx.try_send(results);
        dlg.close();
    });

    dialog.present();
    rx.recv().await.unwrap_or_default()
}

