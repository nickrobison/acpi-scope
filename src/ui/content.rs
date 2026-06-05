use adw::prelude::*;
use adw::StatusPage;
use gtk4::{
    Label, ScrolledWindow, Stack, TextMark, TextView, TextBuffer,
};

#[derive(Clone)]
pub struct ContentArea {
    pub header_label: Label,
    pub text_buffer: TextBuffer,
    pub text_view: TextView,
    pub stack: Stack,
    #[allow(dead_code)]
    pub status_page: StatusPage,
}

pub fn create_content_area() -> ContentArea {
    let header_label = Label::new(None);
    header_label.add_css_class("heading");

    let scrolled_window = ScrolledWindow::new();
    let text_buffer = TextBuffer::new(None);
    let text_view = TextView::with_buffer(&text_buffer);
    text_view.set_editable(false);
    text_view.set_monospace(true);
    scrolled_window.set_child(Some(&text_view));

    let status_page = StatusPage::new();
    status_page.set_title("No Table Loaded");
    status_page.set_description(Some("Open an ACPI table file to begin"));
    status_page.set_icon_name(Some("document-open-symbolic"));

    let stack = Stack::new();
    stack.add_titled(&status_page, Some("empty"), "Empty");
    stack.add_titled(&scrolled_window, Some("content"), "Content");
    stack.set_visible_child(&status_page);

    ContentArea {
        header_label,
        text_buffer,
        text_view,
        stack,
        status_page,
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

    pub fn set_loaded(&self, loaded: bool) {
        let child = if loaded {
            self.stack.child_by_name("content")
        } else {
            self.stack.child_by_name("empty")
        };
        if let Some(ref child) = child {
            self.stack.set_visible_child(child);
        }
    }
}
