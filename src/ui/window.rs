use adw::prelude::*;
use adw::{Application, ApplicationWindow};
use gtk4::{FileDialog, Orientation};

use crate::ui::header::create_header_bar;
use crate::ui::content::create_content_area;
use crate::ui::callbacks::handle_file_selection;

pub fn setup_async_ui(app: &Application) {
    let window = ApplicationWindow::builder()
        .application(app)
        .default_width(800)
        .default_height(600)
        .title("acpi-scope")
        .build();

    let (header_bar, open_button) = create_header_bar(app);

    let content = create_content_area();

    let vbox = gtk4::Box::new(Orientation::Vertical, 0);
    window.set_content(Some(&vbox));
    vbox.append(&header_bar);
    vbox.append(&content.header_label);
    vbox.append(&content.scrolled_window);

    let file_dialog = FileDialog::builder()
        .title("Open ACPI Table")
        .accept_label("Open")
        .build();

    handle_file_selection(
        &open_button,
        file_dialog,
        content.header_label.clone(),
        content.text_buffer.clone(),
    );

    window.present();
}
