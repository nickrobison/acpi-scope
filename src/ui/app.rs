use adw::Application;

pub fn setup_app() -> Application {
    Application::builder()
        .application_id("com.acpiscope.app")
        .build()
}
