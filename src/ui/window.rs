use adw::prelude::*;
use adw::{Application, ApplicationWindow, HeaderBar};
use gtk4::{Label, MenuButton, Orientation, Popover, TextView, TextBuffer, FileDialog};

pub fn setup_app() -> Application {
    Application::builder()
        .application_id("com.acpiscope.app")
        .build()
}

pub fn setup_async_ui(app: &Application) {
    let window = ApplicationWindow::builder()
        .application(app)
        .default_width(800)
        .default_height(600)
        .title("acpi-scope")
        .build();

    let header_bar = HeaderBar::new();

    let open_button = gtk4::Button::with_label("Open");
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
    let app_for_quit = app.clone();

    #[allow(deprecated)]
    let about_item = gtk4::Button::with_label("About");
    about_item.add_css_class("flat");
    #[allow(deprecated)]
    about_item.connect_clicked(move |_| {
        about_window_clone.present();
    });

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

    let vbox = gtk4::Box::new(Orientation::Vertical, 0);
    window.set_content(Some(&vbox));
    vbox.append(&header_bar);

    let dsl_header = Label::new(None);
    dsl_header.set_css_classes(&["heading"]);
    dsl_header.set_margin_top(6);
    dsl_header.set_margin_bottom(6);
    dsl_header.set_margin_start(12);
    vbox.append(&dsl_header);

    let dsl_scrolled = gtk4::ScrolledWindow::new();
    vbox.append(&dsl_scrolled);
    let buffer = TextBuffer::new(None);
    let text_view = TextView::with_buffer(&buffer);
    text_view.set_editable(false);
    dsl_scrolled.set_child(Some(&text_view));

    let file_dialog = FileDialog::builder()
        .title("Open ACPI Table")
        .accept_label("Open")
        .build();

    let buffer_clone = buffer.clone();
    let header_clone = dsl_header.clone();

    open_button.connect_clicked(move |_| {
        let buffer_spawn = buffer_clone.clone();
        let header_spawn = header_clone.clone();
        file_dialog.open(None::<&gtk4::Window>, None::<&gtk4::gio::Cancellable>, move |result| {
            if let Ok(file) = result {
                let path = file.path().unwrap_or_default();
                
                gtk4::glib::spawn_future_local(async move {
                    match std::fs::read(&path) {
                        Ok(data) => {
                            if !crate::acpi::is_valid_acpi_signature(&data) {
                                header_spawn.set_text("Invalid ACPI table signature");
                                buffer_spawn.set_text("");
                                return;
                            }
                            
                            match crate::acpi::start_disassembly(&path) {
                                Ok(mut child) => {
                                    let _ = child.wait();
                                    let dsl = crate::acpi::read_disassembly_result(&path);
                                    if let Ok(dsl_content) = dsl {
                                        buffer_spawn.set_text(&dsl_content);
                                        let name = path.file_name()
                                            .and_then(|n| n.to_str())
                                            .unwrap_or("Unknown");
                                        header_spawn.set_text(&format!("DSL Output: {}", name));
                                    }
                                }
                                Err(e) => {
                                    buffer_spawn.set_text(&format!("Disassembly failed: {}", e));
                                    header_spawn.set_text("Error");
                                }
                            }
                        }
                        Err(e) => {
                            buffer_spawn.set_text(&format!("Failed to read file: {}", e));
                            header_spawn.set_text("Error");
                        }
                    }
                });
            }
        });
    });

    window.present();
}