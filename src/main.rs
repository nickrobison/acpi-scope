mod acpi;
mod messages;
mod ui;
mod error;

use adw::prelude::*;
use tokio::runtime::Runtime;

fn main() {
    let rt = Runtime::new().expect("Failed to create Tokio runtime");
    let _guard = rt.enter();

    let app = ui::setup_app();

    app.connect_activate(|app| {
        match acpi::discover_tables() {
            Ok(tables) => ui::setup_async_ui(app, tables),
            Err(e) => eprintln!("Failed to discover ACPI tables: {}", e),
        }
    });

    app.run();
}