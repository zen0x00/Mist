use gtk4::prelude::*;
use gtk4::{Entry, Label, MessageDialog, ResponseType, Window};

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

