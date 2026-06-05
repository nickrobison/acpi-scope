use adw::{Application, StyleManager};

pub fn setup_app() -> Application {
    let app = Application::builder()
        .application_id("com.acpiscope.app")
        .build();

    StyleManager::default()
        .set_color_scheme(adw::ColorScheme::PreferLight);

    app
}
