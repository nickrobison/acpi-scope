use adw::prelude::*;
use adw::{Application, ApplicationWindow, HeaderBar};
use gtk4::{Label, ListBox, ListBoxRow, MenuButton, Orientation, Popover, TextView, TextBuffer};

pub fn setup_app() -> Application {
    Application::builder()
        .application_id("com.acpiscope.app")
        .build()
}

pub fn setup_async_ui(app: &Application, tables: Vec<crate::messages::TableInfo>) {
    let window = ApplicationWindow::builder()
        .application(app)
        .default_width(800)
        .default_height(600)
        .title("acpi-scope")
        .build();

    let header_bar = HeaderBar::new();
    header_bar.set_title_widget(Some(&Label::new(Some("acpi-scope"))));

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
    let app_clone = app.clone();

    // Use ListBox with flat buttons for a menu-like appearance
    let menu_list = ListBox::new();
    menu_list.add_css_class("menu");

    let about_item = gtk4::Button::with_label("About");
    about_item.add_css_class("flat");
    let quit_item = gtk4::Button::with_label("Quit");
    quit_item.add_css_class("flat");

    #[allow(deprecated)]
    about_item.connect_clicked(move |_| {
        about_window_clone.present();
    });

    #[allow(deprecated)]
    quit_item.connect_clicked(move |_| {
        app_clone.quit();
    });

    let about_row = gtk4::Box::new(Orientation::Horizontal, 0);
    about_row.set_hexpand(true);
    about_row.set_margin_top(2);
    about_row.set_margin_bottom(2);
    about_row.append(&about_item);
    menu_list.append(&about_row);

    let quit_row = gtk4::Box::new(Orientation::Horizontal, 0);
    quit_row.set_hexpand(true);
    quit_row.set_margin_top(2);
    quit_row.set_margin_bottom(2);
    quit_row.append(&quit_item);
    menu_list.append(&quit_row);

    popover.set_child(Some(&menu_list));
    menu_button.set_popover(Some(&popover));

    let vbox = gtk4::Box::new(Orientation::Vertical, 0);
    window.set_content(Some(&vbox));
    vbox.append(&header_bar);

    let hbox = gtk4::Box::new(Orientation::Horizontal, 0);
    vbox.append(&hbox);

    let left_pane = gtk4::Box::new(Orientation::Vertical, 0);
    left_pane.set_hexpand(false);
    left_pane.set_width_request(300);

    let table_header = gtk4::Box::new(Orientation::Horizontal, 12);
    table_header.set_css_classes(&["header-bar"]);
    table_header.set_margin_top(6);
    table_header.set_margin_bottom(6);
    table_header.set_margin_start(12);
    table_header.set_margin_end(12);

    let name_header = Label::new(Some("Name"));
    name_header.set_halign(gtk4::Align::Start);
    name_header.set_hexpand(true);
    table_header.append(&name_header);

    let size_header = Label::new(Some("Size"));
    size_header.set_halign(gtk4::Align::Start);
    table_header.append(&size_header);

    let oem_header = Label::new(Some("OEM ID"));
    oem_header.set_halign(gtk4::Align::Start);
    table_header.append(&oem_header);
    left_pane.append(&table_header);

    let separator = gtk4::Separator::new(gtk4::Orientation::Horizontal);
    left_pane.append(&separator);

    let scrolled = gtk4::ScrolledWindow::new();
    left_pane.append(&scrolled);
    let list_box = ListBox::new();
    scrolled.set_child(Some(&list_box));

    let right_pane = gtk4::Box::new(Orientation::Vertical, 0);
    let dsl_header = Label::new(Some("DSL Output"));
    dsl_header.set_css_classes(&["heading"]);
    dsl_header.set_margin_top(6);
    dsl_header.set_margin_bottom(6);
    dsl_header.set_margin_start(12);
    right_pane.append(&dsl_header);

    let dsl_scrolled = gtk4::ScrolledWindow::new();
    right_pane.append(&dsl_scrolled);
    let buffer = TextBuffer::new(None);
    let text_view = TextView::with_buffer(&buffer);
    text_view.set_editable(false);
    dsl_scrolled.set_child(Some(&text_view));
    hbox.append(&left_pane);
    hbox.append(&right_pane);

    if tables.is_empty() {
        let row = gtk4::Box::new(Orientation::Horizontal, 12);
        row.set_margin_start(12);
        row.set_margin_end(12);
        row.set_margin_top(6);
        row.set_margin_bottom(6);
        let label = Label::new(Some("No ACPI tables found"));
        row.append(&label);
        list_box.append(&row);
    }

    for table in &tables {
        let row = ListBoxRow::new();
        let row_box = gtk4::Box::new(Orientation::Horizontal, 12);
        row_box.set_margin_start(12);
        row_box.set_margin_end(12);
        row_box.set_margin_top(6);
        row_box.set_margin_bottom(6);

        let name_label = Label::new(Some(&table.name));
        name_label.set_halign(gtk4::Align::Start);
        name_label.set_hexpand(true);
        row_box.append(&name_label);

        let size_label = Label::new(Some(&format!("{} bytes", table.size)));
        size_label.set_halign(gtk4::Align::Start);
        row_box.append(&size_label);

        let oem_label = Label::new(Some(&table.oem_id));
        oem_label.set_halign(gtk4::Align::Start);
        row_box.append(&oem_label);

        row.set_child(Some(&row_box));
        row.add_css_class("activatable");

        let path_for_disasm = table.path.clone();
        let buffer_clone = buffer.clone();

        let path_inner = path_for_disasm.clone();
        let buffer_inner = buffer_clone.clone();
        
        row.connect_activate(move |_| {
            let path_spawn = path_inner.clone();
            let buffer_spawn = buffer_inner.clone();
            
            gtk4::glib::spawn_future_local(async move {
                match crate::acpi::start_disassembly(&path_spawn) {
                    Ok(mut child) => {
                        let _ = child.wait();
                        let dsl = crate::acpi::read_disassembly_result(&path_spawn);
                        if let Ok(dsl_content) = dsl {
                            buffer_spawn.set_text(&dsl_content);
                        }
                    }
                    Err(e) => {
                        buffer_spawn.set_text(&format!("Disassembly failed: {}", e));
                    }
                }
            });
        });

        list_box.append(&row);
    }

    window.present();
}