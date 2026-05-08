use gtk4::prelude::*;
use gtk4::{Box as GtkBox, Button, Entry, Label, Orientation};
use crate::app::State;

pub fn build_toolbar(_state: State) -> GtkBox {
    let bar = GtkBox::new(Orientation::Horizontal, 8);
    bar.add_css_class("glass-toolbar");
    bar.set_margin_start(8);
    bar.set_margin_end(8);
    bar.set_margin_top(6);
    bar.set_margin_bottom(6);

    let back_btn = Button::with_label("←");
    let fwd_btn = Button::with_label("→");

    let breadcrumb = Label::new(Some("~"));
    breadcrumb.set_hexpand(true);
    breadcrumb.set_halign(gtk4::Align::Start);

    let search = Entry::new();
    search.set_placeholder_text(Some("Search…"));
    search.set_width_chars(22);

    bar.append(&back_btn);
    bar.append(&fwd_btn);
    bar.append(&breadcrumb);
    bar.append(&search);

    bar
}
