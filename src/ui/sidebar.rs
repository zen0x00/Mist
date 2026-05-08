use gtk4::prelude::*;
use gtk4::{Box as GtkBox, Label, Orientation};
use crate::app::State;

pub fn build_sidebar(_state: State) -> GtkBox {
    let sidebar = GtkBox::new(Orientation::Vertical, 0);
    sidebar.add_css_class("sidebar");
    sidebar.set_width_request(180);

    let label = Label::new(Some("PLACES"));
    label.set_margin_top(8);
    label.set_margin_start(8);
    sidebar.append(&label);

    sidebar
}
