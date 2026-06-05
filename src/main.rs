mod acpi;
mod error;
mod messages;
mod ui;

use adw::prelude::*;
use tokio::runtime::Runtime;

fn main() {
    let rt = Runtime::new().expect("Failed to create Tokio runtime");
    let _guard = rt.enter();

    let app = ui::setup_app();

    app.connect_activate(|app| {
        ui::setup_async_ui(app);
    });

    app.run();
}
