#![allow(deprecated)]

use adw::prelude::*;
use adw::{ActionRow, Application, HeaderBar};
use gtk4::{Button, ListBox, MenuButton, Popover};

pub fn create_header_bar(app: &Application) -> (HeaderBar, Button) {
    let header_bar = HeaderBar::new();

    let open_button = Button::with_label("Open");
    open_button.add_css_class("flat");
    header_bar.pack_start(&open_button);

    let menu_button = MenuButton::new();
    menu_button.set_icon_name("open-menu-symbolic");
    header_bar.pack_end(&menu_button);

    let popover = Popover::new();
    let list_box = ListBox::new();
    list_box.set_selection_mode(gtk4::SelectionMode::None);
    list_box.add_css_class("boxed-list");

    let about_row = ActionRow::new();
    about_row.set_title("About");
    about_row.set_activatable(true);
    let app_about = app.clone();
    about_row.connect_activated(move |_| {
        let about = adw::AboutWindow::builder()
            .application_name("acpi-scope")
            .version("0.1.0")
            .developer_name("Placeholder text")
            .license_type(gtk4::License::Gpl30)
            .comments("ACPI table browser and disassembler")
            .build();
        about.set_transient_for(app_about.active_window().as_ref());
        about.present();
    });
    list_box.append(&about_row);

    let quit_row = ActionRow::new();
    quit_row.set_title("Quit");
    quit_row.set_activatable(true);
    let app_q = app.clone();
    quit_row.connect_activated(move |_| {
        app_q.quit();
    });
    list_box.append(&quit_row);

    popover.set_child(Some(&list_box));
    menu_button.set_popover(Some(&popover));

    (header_bar, open_button)
}
