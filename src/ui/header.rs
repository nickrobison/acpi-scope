use adw::prelude::*;
use adw::{Application, HeaderBar};
use gtk4::{Button, MenuButton, Orientation, Popover};

pub fn create_header_bar(app: &Application) -> (HeaderBar, Button) {
    let header_bar = HeaderBar::new();

    let open_button = Button::with_label("Open");
    open_button.add_css_class("flat");
    header_bar.pack_start(&open_button);

    let menu_button = MenuButton::new();
    menu_button.set_icon_name("open-menu-symbolic");
    header_bar.pack_end(&menu_button);

    let popover = Popover::new();

    #[allow(deprecated)]
    let about_window = adw::AboutWindow::builder()
        .application_name("acpi-scope")
        .version("0.1.0")
        .developer_name("Placeholder text")
        .license_type(gtk4::License::Gpl30)
        .comments("ACPI table browser and disassembler")
        .build();

    let about_window_clone = about_window.clone();
    #[allow(deprecated)]
    let about_item = gtk4::Button::with_label("About");
    about_item.add_css_class("flat");
    #[allow(deprecated)]
    about_item.connect_clicked(move |_| {
        about_window_clone.present();
    });

    let app_for_quit = app.clone();
    let quit_item = gtk4::Button::with_label("Quit");
    quit_item.add_css_class("flat");
    quit_item.connect_clicked(move |_| {
        app_for_quit.quit();
    });

    let popover_box = gtk4::Box::new(Orientation::Vertical, 0);
    popover.set_child(Some(&popover_box));
    popover_box.append(&about_item);
    popover_box.append(&quit_item);
    menu_button.set_popover(Some(&popover));

    (header_bar, open_button)
}
