pub mod column;
pub mod preview;

use gtk4::prelude::*;
use gtk4::{Box as GtkBox, Orientation, ScrolledWindow};
use crate::app::State;

pub fn build_miller(_state: State) -> ScrolledWindow {
    let scroll = ScrolledWindow::new();
    scroll.set_policy(gtk4::PolicyType::Automatic, gtk4::PolicyType::Never);

    let columns_box = GtkBox::new(Orientation::Horizontal, 0);
    scroll.set_child(Some(&columns_box));

    scroll
}
