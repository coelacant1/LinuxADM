mod window;
mod server_dialog;
mod server_dialog_connection;
mod add_server_dialog;
mod edit_server_dialog;
mod remove_server_dialog;
mod tree_view;
mod object_list;
mod property_view;
mod context_menu;
mod edit_dialog;

use gtk4::prelude::*;
use gtk4::{Application, gio};
use libadwaita as adw;
use adw::prelude::*;

use crate::config::AppConfig;
use anyhow::Result;

pub fn run_gui_sync(config: AppConfig, server: Option<String>) -> Result<()> {
    // Initialize libadwaita first
    adw::init().expect("Failed to initialize libadwaita");
    
    // Set up style manager for proper theming (do this BEFORE GTK settings)
    let style_manager = adw::StyleManager::default();
    style_manager.set_color_scheme(adw::ColorScheme::Default);
    
    // Override GTK settings to prevent dark theme warning
    let gtk_settings = gtk4::Settings::default().expect("Failed to get GTK settings");
    gtk_settings.reset_property("gtk-application-prefer-dark-theme");
    
    // Initialize GTK with proper flags for both X11 and Wayland
    let app = Application::builder()
        .application_id("com.github.linuxadm")
        .flags(gio::ApplicationFlags::FLAGS_NONE)
        .build();

    let config_clone = config.clone();
    let server_clone = server.clone();
    
    app.connect_activate(move |app| {
        build_ui(app, config_clone.clone(), server_clone.clone());
    });

    // Run the application with empty args (we handle args ourselves)
    app.run_with_args::<String>(&[]);
    Ok(())
}

// Keep async version for compatibility
pub async fn run_gui(config: AppConfig, server: Option<String>) -> Result<()> {
    run_gui_sync(config, server)
}

fn build_ui(app: &Application, config: AppConfig, server: Option<String>) {
    let window = window::MainWindow::new(app, config, server);
    window.present();
}
