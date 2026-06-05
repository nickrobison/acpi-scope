use adw::prelude::*;
use gtk4::{Button, Label, TextBuffer, FileDialog};

pub fn handle_file_selection(
    open_button: &Button,
    file_dialog: FileDialog,
    header_label: Label,
    buffer: TextBuffer,
) {
    open_button.connect_clicked(move |_| {
        let buffer_spawn = buffer.clone();
        let header_spawn = header_label.clone();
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
}
