use adw::prelude::*;
use adw::{Application, ApplicationWindow};
use glib::MainContext;
use std::time::Duration;
use tokio::runtime::Runtime;
use tokio::time::sleep;

fn main() {
    let rt = Runtime::new().expect("Failed to create Tokio runtime");
    let _guard = rt.enter();

    let app = Application::builder()
        .application_id("com.acpiscope.app")
        .build();

    app.connect_activate(move |app| {
        let status_page = adw::StatusPage::new();
        status_page.set_title("Hello, World!");
        status_page.set_description(Some("Welcome to acpi-scope"));

        let window = ApplicationWindow::builder()
            .application(app)
            .default_width(400)
            .default_height(300)
            .title("acpi-scope")
            .content(&status_page)
            .build();

        window.present();

        MainContext::default().spawn_local(async {
            sleep(Duration::from_secs(2)).await;
            println!("Tokio async task completed after 2 seconds");
        });
    });

    app.run();
}
