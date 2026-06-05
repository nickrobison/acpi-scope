use adw::prelude::*;
use gtk4::{Label, Box, Button};

pub fn clear_breadcrumb(container: &Box) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }
}

pub fn set_breadcrumb(container: &Box, segments: &[String]) {
    clear_breadcrumb(container);

    for (i, segment) in segments.iter().enumerate() {
        if i > 0 {
            let sep = Label::new(Some("▸"));
            sep.add_css_class("dim-label");
            container.append(&sep);
        }
        let btn = Button::with_label(segment);
        btn.add_css_class("flat");
        btn.add_css_class("title-4");
        container.append(&btn);
    }

    container.set_visible(true);
}
