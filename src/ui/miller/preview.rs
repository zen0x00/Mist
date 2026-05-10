use gtk4::prelude::*;
use gtk4::{Box as GtkBox, Label, Orientation, Picture, ScrolledWindow, TextBuffer, TextView, WrapMode};
use std::sync::Arc;
use tokio::runtime::Runtime;
use crate::fs::FileEntry;
use glib;
use async_channel;

const TEXT_SIZE_LIMIT: u64 = 2 * 1024 * 1024; // 2 MB

pub fn build_preview(entry: &FileEntry, rt: Arc<Runtime>) -> GtkBox {
    let pane = GtkBox::new(Orientation::Vertical, 12);
    pane.add_css_class("preview-pane");
    pane.set_width_request(300);
    pane.set_vexpand(true);

    if entry.is_broken_symlink {
        let lbl = Label::new(Some("⚠ Broken symlink"));
        lbl.add_css_class("error-row");
        pane.append(&lbl);
        return pane;
    }

    let ext = entry.path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    if is_image(&ext) {
        show_image(&pane, entry);
    } else if is_text(&ext) {
        if entry.size <= TEXT_SIZE_LIMIT {
            show_text(&pane, entry, rt);
        } else {
            show_metadata(&pane, entry);
            let note = Label::new(Some("File too large to preview (> 2 MB)"));
            note.set_halign(gtk4::Align::Start);
            pane.append(&note);
        }
    } else {
        show_metadata(&pane, entry);
    }

    pane
}

fn is_image(ext: &str) -> bool {
    matches!(ext, "png" | "jpg" | "jpeg" | "webp" | "svg" | "gif" | "bmp" | "ico")
}

fn is_text(ext: &str) -> bool {
    matches!(
        ext,
        "txt" | "md" | "rs" | "py" | "js" | "ts" | "json" | "toml" | "yaml" | "yml"
        | "sh" | "bash" | "zsh" | "fish" | "css" | "html" | "xml" | "csv" | "log"
        | "c" | "cpp" | "h" | "go" | "java" | "rb" | "lua" | "vim" | "conf" | "ini"
    )
}

fn show_image(pane: &GtkBox, entry: &FileEntry) {
    let picture = Picture::for_filename(&entry.path);
    picture.set_can_shrink(true);
    picture.set_vexpand(true);
    pane.append(&picture);
    append_metadata_labels(pane, entry);
}

fn show_text(pane: &GtkBox, entry: &FileEntry, rt: Arc<Runtime>) {
    let path = entry.path.clone();
    let pane_clone = pane.clone();
    let entry_clone = entry.clone();

    let (tx, rx) = async_channel::bounded::<String>(1);
    rt.spawn(async move {
        let content = tokio::task::spawn_blocking(move || {
            std::fs::read_to_string(&path)
                .unwrap_or_else(|e| format!("(could not read file: {})", e))
        })
        .await
        .unwrap_or_else(|_| "(read error)".to_string());
        let _ = tx.send(content).await;
    });

    glib::spawn_future_local(async move {
        let content = rx.recv().await.unwrap_or_else(|_| "(read error)".to_string());

        let buffer = TextBuffer::new(None);
        buffer.set_text(&content);

        let view = TextView::with_buffer(&buffer);
        view.set_editable(false);
        view.set_cursor_visible(false);
        view.set_monospace(true);
        view.set_wrap_mode(WrapMode::Word);

        let scroll = ScrolledWindow::new();
        scroll.set_vexpand(true);
        scroll.set_child(Some(&view));
        pane_clone.append(&scroll);
        append_metadata_labels(&pane_clone, &entry_clone);
    });
}

fn show_metadata(pane: &GtkBox, entry: &FileEntry) {
    let name = Label::new(Some(&entry.name));
    name.add_css_class("title-3");
    name.set_wrap(true);
    name.set_halign(gtk4::Align::Start);
    pane.append(&name);
    append_metadata_labels(pane, entry);
}

fn append_metadata_labels(pane: &GtkBox, entry: &FileEntry) {
    let size_str = entry.display_size();
    if !size_str.is_empty() {
        let size_lbl = Label::new(Some(&size_str));
        size_lbl.set_halign(gtk4::Align::Start);
        pane.append(&size_lbl);
    }

    let path_str = entry.path.to_string_lossy().into_owned();
    let path_lbl = Label::new(Some(&path_str));
    path_lbl.set_halign(gtk4::Align::Start);
    path_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::Middle);
    pane.append(&path_lbl);
}
