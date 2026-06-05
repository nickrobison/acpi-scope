use adw::prelude::*;
use gtk4::{
    Label, Overlay, ScrolledWindow, TextMark, TextView, TextBuffer,
};

#[derive(Clone)]
pub struct ContentArea {
    pub header_label: Label,
    pub text_buffer: TextBuffer,
    pub text_view: TextView,
    #[allow(dead_code)]
    pub scrolled_window: ScrolledWindow,
    #[allow(dead_code)]
    pub placeholder: Label,
    #[allow(dead_code)]
    pub overlay: Overlay,
}

pub fn create_content_area() -> ContentArea {
    let header_label = Label::new(None);
    header_label.set_margin_top(6);
    header_label.set_margin_bottom(6);
    header_label.set_margin_start(12);

    let scrolled_window = ScrolledWindow::new();
    let text_buffer = TextBuffer::new(None);
    let text_view = TextView::with_buffer(&text_buffer);
    text_view.set_editable(false);
    text_view.set_monospace(true);
    scrolled_window.set_child(Some(&text_view));

    let placeholder = Label::new(Some("No table loaded"));
    placeholder.set_halign(gtk4::Align::Center);
    placeholder.set_valign(gtk4::Align::Center);
    placeholder.set_vexpand(true);

    let overlay = Overlay::new();
    overlay.set_child(Some(&scrolled_window));
    overlay.add_overlay(&placeholder);

    ContentArea {
        header_label,
        text_buffer,
        text_view,
        scrolled_window,
        placeholder,
        overlay,
    }
}

impl ContentArea {
    pub fn scroll_to_line(&self, line: usize) {
        let line = line.saturating_sub(1) as i32;
        if let Some(start_iter) = self.text_buffer.iter_at_line(line) {
            let mark = TextMark::new(None, false);
            self.text_buffer.add_mark(&mark, &start_iter);
            self.text_view.scroll_mark_onscreen(&mark);
        }
    }

    #[allow(dead_code)]
    pub fn set_loaded(&self, loaded: bool) {
        self.placeholder.set_visible(!loaded);
    }
}
