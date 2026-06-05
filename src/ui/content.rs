use adw::prelude::*;
use gtk4::{Label, ScrolledWindow, TextView, TextBuffer};

pub struct ContentArea {
    pub header_label: Label,
    pub text_buffer: TextBuffer,
    pub scrolled_window: ScrolledWindow,
}

pub fn create_content_area() -> ContentArea {
    let header_label = Label::new(None);
    header_label.set_css_classes(&["heading"]);
    header_label.set_margin_top(6);
    header_label.set_margin_bottom(6);
    header_label.set_margin_start(12);

    let scrolled_window = ScrolledWindow::new();
    let text_buffer = TextBuffer::new(None);
    let text_view = TextView::with_buffer(&text_buffer);
    text_view.set_editable(false);
    scrolled_window.set_child(Some(&text_view));

    ContentArea {
        header_label,
        text_buffer,
        scrolled_window,
    }
}
