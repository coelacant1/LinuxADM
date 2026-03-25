use gtk4::prelude::*;
use gtk4::{Box, Orientation, Label, Entry, Button, Window, CheckButton, ComboBoxText};
use gtk4::glib;
use libadwaita as adw;
use std::path::PathBuf;

use crate::config::{AppConfig, ServerConfig, ServerType};

pub fn show_add_server_dialog<F>(parent: &adw::ApplicationWindow, config_path: &PathBuf, on_server_added: F)
where
    F: Fn() + 'static,
{
    let window = Window::builder()
        .title("Add Server")
        .modal(true)
        .transient_for(parent)
        .default_width(500)
        .default_height(550)
        .build();
    
    let content = Box::new(Orientation::Vertical, 12);
    content.set_margin_top(24);
    content.set_margin_bottom(24);
    content.set_margin_start(24);
    content.set_margin_end(24);
    
    // Title
    let title = Label::new(Some("Add New Server"));
    title.add_css_class("title-2");
    content.append(&title);
    
    // Server Name
    let name_label = Label::new(Some("Server Name:"));
    name_label.set_halign(gtk4::Align::Start);
    name_label.set_margin_top(12);
    content.append(&name_label);
    
    let name_entry = Entry::new();
    name_entry.set_placeholder_text(Some("e.g., Production DC"));
    content.append(&name_entry);
    
    // Server Type
    let type_label = Label::new(Some("Server Type:"));
    type_label.set_halign(gtk4::Align::Start);
    type_label.set_margin_top(12);
    content.append(&type_label);
    
    let type_combo = ComboBoxText::new();
    type_combo.append(Some("ad"), "Active Directory");
    type_combo.append(Some("ldap"), "Generic LDAP");
    type_combo.set_active_id(Some("ad"));
    content.append(&type_combo);
    
    // Hostname
    let host_label = Label::new(Some("Hostname or IP:"));
    host_label.set_halign(gtk4::Align::Start);
    host_label.set_margin_top(12);
    content.append(&host_label);
    
    let host_entry = Entry::new();
    host_entry.set_placeholder_text(Some("e.g., dc.example.com"));
    content.append(&host_entry);
    
    // Port
    let port_label = Label::new(Some("Port (optional):"));
    port_label.set_halign(gtk4::Align::Start);
    port_label.set_margin_top(12);
    content.append(&port_label);
    
    let port_entry = Entry::new();
    port_entry.set_placeholder_text(Some("Default: 389 (LDAP) or 636 (LDAPS)"));
    content.append(&port_entry);
    
    // Base DN
    let basedn_label = Label::new(Some("Base DN:"));
    basedn_label.set_halign(gtk4::Align::Start);
    basedn_label.set_margin_top(12);
    content.append(&basedn_label);
    
    let basedn_entry = Entry::new();
    basedn_entry.set_placeholder_text(Some("e.g., DC=example,DC=com"));
    content.append(&basedn_entry);
    
    // TLS options
    let tls_box = Box::new(Orientation::Horizontal, 12);
    tls_box.set_margin_top(12);
    
    let tls_check = CheckButton::with_label("Use TLS");
    let starttls_check = CheckButton::with_label("Use STARTTLS");
    
    tls_box.append(&tls_check);
    tls_box.append(&starttls_check);
    content.append(&tls_box);
    
    // Status label
    let status_label = Label::new(None);
    status_label.set_margin_top(12);
    content.append(&status_label);
    
    // Buttons
    let button_box = Box::new(Orientation::Horizontal, 6);
    button_box.set_halign(gtk4::Align::End);
    button_box.set_margin_top(12);
    
    let cancel_button = Button::with_label("Cancel");
    let add_button = Button::with_label("Add Server");
    add_button.add_css_class("suggested-action");
    
    button_box.append(&cancel_button);
    button_box.append(&add_button);
    content.append(&button_box);
    
    window.set_child(Some(&content));
    
    // Connect signals
    let window_clone = window.clone();
    cancel_button.connect_clicked(move |_| {
        window_clone.close();
    });
    
    let window_clone = window.clone();
    let status_clone = status_label.clone();
    let config_path_clone = config_path.clone();
    
    add_button.connect_clicked(move |_| {
        let name = name_entry.text().to_string();
        let host = host_entry.text().to_string();
        let base_dn = basedn_entry.text().to_string();
        
        // Validate inputs
        if name.is_empty() || host.is_empty() || base_dn.is_empty() {
            status_clone.set_text("Please fill in all required fields");
            status_clone.add_css_class("error");
            return;
        }
        
        // Parse server type
        let server_type = match type_combo.active_id().as_ref().map(|s| s.as_str()) {
            Some("ad") => ServerType::ActiveDirectory,
            Some("ldap") => ServerType::GenericLDAP,
            _ => ServerType::GenericLDAP,
        };
        
        // Parse port
        let port_text = port_entry.text().to_string();
        let port = if port_text.is_empty() {
            if tls_check.is_active() { 636 } else { 389 }
        } else {
            match port_text.parse::<u16>() {
                Ok(p) => p,
                Err(_) => {
                    status_clone.set_text("Invalid port number");
                    status_clone.add_css_class("error");
                    return;
                }
            }
        };
        
        // Create server config
        let server = ServerConfig {
            name: name.clone(),
            server_type,
            host,
            port,
            use_tls: tls_check.is_active(),
            use_starttls: starttls_check.is_active(),
            base_dn,
            bind_dn: None,
            verify_cert: true,
        };
        
        // Load existing config and add server
        match AppConfig::load(&config_path_clone) {
            Ok(mut config) => {
                config.add_server(server);
                match config.save(&config_path_clone) {
                    Ok(_) => {
                        status_clone.set_text(&format!("Server '{}' added successfully!", name));
                        status_clone.remove_css_class("error");
                        status_clone.add_css_class("success");
                        
                        // Notify parent that server was added
                        on_server_added();
                        
                        // Close the dialog after a short delay
                        let window_clone2 = window_clone.clone();
                        glib::timeout_add_local(std::time::Duration::from_secs(1), move || {
                            window_clone2.close();
                            glib::ControlFlow::Break
                        });
                    }
                    Err(e) => {
                        status_clone.set_text(&format!("Failed to save config: {}", e));
                        status_clone.add_css_class("error");
                    }
                }
            }
            Err(e) => {
                status_clone.set_text(&format!("Failed to load config: {}", e));
                status_clone.add_css_class("error");
            }
        }
    });
    
    window.present();
}
