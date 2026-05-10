use gtk4::prelude::*;
use gtk4::{Box as GtkBox, Button, Entry, Orientation};
use crate::app::State;

pub struct ToolbarWidgets {
    pub bar: GtkBox,
    pub back_btn: Button,
    pub fwd_btn: Button,
    pub breadcrumb: Entry,
    pub search_entry: Entry,
}

pub fn build_toolbar(state: State) -> ToolbarWidgets {
    let bar = GtkBox::new(Orientation::Horizontal, 8);
    bar.add_css_class("glass-toolbar");
    bar.set_margin_start(8);
    bar.set_margin_end(8);
    bar.set_margin_top(6);
    bar.set_margin_bottom(6);

    let back_btn = Button::with_label("←");
    back_btn.set_sensitive(false);

    let fwd_btn = Button::with_label("→");
    fwd_btn.set_sensitive(false);

    let breadcrumb = Entry::new();
    breadcrumb.set_hexpand(true);
    breadcrumb.add_css_class("breadcrumb-entry");

    let path_str = state.borrow().current_path.to_string_lossy().into_owned();
    breadcrumb.set_text(&path_str);

    let search = Entry::new();
    search.set_placeholder_text(Some("Search…"));
    search.set_width_chars(22);

    bar.append(&back_btn);
    bar.append(&fwd_btn);
    bar.append(&breadcrumb);
    bar.append(&search);

    ToolbarWidgets { bar, back_btn, fwd_btn, breadcrumb, search_entry: search }
}
