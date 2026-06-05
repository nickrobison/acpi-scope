use adw::ApplicationWindow;
use adw::prelude::*;
use gtk4::{Button, FileDialog, Label, TextBuffer};

fn show_error_dialog(parent: &ApplicationWindow, message: &str) {
    let dialog = adw::AlertDialog::new(Some("Error"), Some(message));
    dialog.add_response("ok", "OK");
    dialog.choose(Some(parent), None::<&gtk4::gio::Cancellable>, |_| {});
}

pub fn handle_file_selection(
    open_button: &Button,
    file_dialog: FileDialog,
    parent_window: &ApplicationWindow,
    header_label: Label,
    buffer: TextBuffer,
) {
    let window = parent_window.clone();
    open_button.connect_clicked(move |_| {
        let buffer_spawn = buffer.clone();
        let header_spawn = header_label.clone();
        let window = window.clone();
        file_dialog.open(
            None::<&gtk4::Window>,
            None::<&gtk4::gio::Cancellable>,
            move |result| {
                if let Ok(file) = result {
                    let path = file.path().unwrap_or_default();

                    gtk4::glib::spawn_future_local(async move {
                        match std::fs::read(&path) {
                            Ok(data) => {
                                if !crate::acpi::is_valid_acpi_signature(&data) {
                                    show_error_dialog(&window, "Invalid ACPI table signature");
                                    header_spawn.set_text("");
                                    buffer_spawn.set_text("");
                                    return;
                                }

                                match crate::acpi::start_disassembly(&path) {
                                    Ok(mut child) => {
                                        let _ = child.wait();
                                        let dsl = crate::acpi::read_disassembly_result(&path);
                                        match dsl {
                                            Ok(dsl_content) => {
                                                buffer_spawn.set_text(&dsl_content);
                                                let name = path
                                                    .file_name()
                                                    .and_then(|n| n.to_str())
                                                    .unwrap_or("Unknown");
                                                header_spawn
                                                    .set_text(&format!("DSL Output: {}", name));
                                            }
                                            Err(e) => {
                                                show_error_dialog(
                                                    &window,
                                                    &format!(
                                                        "Failed to read disassembly output: {}",
                                                        e
                                                    ),
                                                );
                                                header_spawn.set_text("");
                                                buffer_spawn.set_text("");
                                            }
                                        }
                                    }
                                    Err(e) => {
                                        show_error_dialog(
                                            &window,
                                            &format!("Disassembly failed: {}", e),
                                        );
                                        header_spawn.set_text("");
                                        buffer_spawn.set_text("");
                                    }
                                }
                            }
                            Err(e) => {
                                show_error_dialog(&window, &format!("Failed to read file: {}", e));
                                header_spawn.set_text("");
                                buffer_spawn.set_text("");
                            }
                        }
                    });
                }
            },
        );
    });
}
