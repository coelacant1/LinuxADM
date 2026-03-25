use gtk4::prelude::*;
use gtk4::{Box, Orientation, Label, Entry, Button, Window, CheckButton, ComboBoxText, DropDown, StringList};
use gtk4::glib;
use libadwaita as adw;
use std::path::PathBuf;

use crate::config::{AppConfig, ServerConfig, ServerType};

pub fn show_edit_server_dialog<F>(parent: &adw::ApplicationWindow, config: &AppConfig, config_path: &PathBuf, on_server_edited: F)
where
    F: Fn() + 'static,
{
    let window = Window::builder()
        .title("Edit Server")
        .modal(true)
        .transient_for(parent)
        .default_width(500)
        .default_height(600)
        .build();
    
    let content = Box::new(Orientation::Vertical, 12);
    content.set_margin_top(24);
    content.set_margin_bottom(24);
    content.set_margin_start(24);
    content.set_margin_end(24);
    
    // Title
    let title = Label::new(Some("Edit Server"));
    title.add_css_class("title-2");
    content.append(&title);
    
    if config.servers.is_empty() {
        let message = Label::new(Some("No servers to edit."));
        message.add_css_class("dim-label");
        content.append(&message);
        
        let close_button = Button::with_label("Close");
        close_button.set_halign(gtk4::Align::End);
        
        let window_clone = window.clone();
        close_button.connect_clicked(move |_| {
            window_clone.close();
        });
        
        content.append(&close_button);
        window.set_child(Some(&content));
        window.present();
        return;
    }
    
    // Server selection
    let select_label = Label::new(Some("Select server to edit:"));
    select_label.set_halign(gtk4::Align::Start);
    select_label.set_margin_bottom(8);
    content.append(&select_label);
    
    let server_list = StringList::new(&[]);
    for server in &config.servers {
        server_list.append(&server.name);
    }
    
    let server_dropdown = DropDown::new(Some(server_list), Option::<gtk4::Expression>::None);
    server_dropdown.set_selected(0);
    content.append(&server_dropdown);
    
    // Form fields (initially populated with first server)
    let first_server = &config.servers[0];
    
    // Server Name
    let name_label = Label::new(Some("Server Name:"));
    name_label.set_halign(gtk4::Align::Start);
    name_label.set_margin_top(12);
    content.append(&name_label);
    
    let name_entry = Entry::new();
    name_entry.set_text(&first_server.name);
    content.append(&name_entry);
    
    // Server Type
    let type_label = Label::new(Some("Server Type:"));
    type_label.set_halign(gtk4::Align::Start);
    type_label.set_margin_top(12);
    content.append(&type_label);
    
    let type_combo = ComboBoxText::new();
    type_combo.append(Some("ad"), "Active Directory");
    type_combo.append(Some("ldap"), "Generic LDAP");
    match first_server.server_type {
        ServerType::ActiveDirectory => { type_combo.set_active_id(Some("ad")); },
        ServerType::GenericLDAP => { type_combo.set_active_id(Some("ldap")); },
    }
    content.append(&type_combo);
    
    // Hostname
    let host_label = Label::new(Some("Hostname or IP:"));
    host_label.set_halign(gtk4::Align::Start);
    host_label.set_margin_top(12);
    content.append(&host_label);
    
    let host_entry = Entry::new();
    host_entry.set_text(&first_server.host);
    content.append(&host_entry);
    
    // Port
    let port_label = Label::new(Some("Port:"));
    port_label.set_halign(gtk4::Align::Start);
    port_label.set_margin_top(12);
    content.append(&port_label);
    
    let port_entry = Entry::new();
    port_entry.set_text(&first_server.port.to_string());
    content.append(&port_entry);
    
    // Base DN
    let basedn_label = Label::new(Some("Base DN:"));
    basedn_label.set_halign(gtk4::Align::Start);
    basedn_label.set_margin_top(12);
    content.append(&basedn_label);
    
    let basedn_entry = Entry::new();
    basedn_entry.set_text(&first_server.base_dn);
    content.append(&basedn_entry);
    
    // TLS options
    let tls_box = Box::new(Orientation::Horizontal, 12);
    tls_box.set_margin_top(12);
    
    let tls_check = CheckButton::with_label("Use TLS");
    tls_check.set_active(first_server.use_tls);
    
    let starttls_check = CheckButton::with_label("Use STARTTLS");
    starttls_check.set_active(first_server.use_starttls);
    
    tls_box.append(&tls_check);
    tls_box.append(&starttls_check);
    content.append(&tls_box);
    
    // Status label
    let status_label = Label::new(None);
    status_label.set_margin_top(12);
    content.append(&status_label);
    
    // Update form when selection changes
    let config_clone = config.clone();
    let name_entry_clone = name_entry.clone();
    let type_combo_clone = type_combo.clone();
    let host_entry_clone = host_entry.clone();
    let port_entry_clone = port_entry.clone();
    let basedn_entry_clone = basedn_entry.clone();
    let tls_check_clone = tls_check.clone();
    let starttls_check_clone = starttls_check.clone();
    
    server_dropdown.connect_selected_notify(move |dropdown| {
        let idx = dropdown.selected() as usize;
        if idx < config_clone.servers.len() {
            let server = &config_clone.servers[idx];
            name_entry_clone.set_text(&server.name);
            match server.server_type {
                ServerType::ActiveDirectory => { type_combo_clone.set_active_id(Some("ad")); },
                ServerType::GenericLDAP => { type_combo_clone.set_active_id(Some("ldap")); },
            }
            host_entry_clone.set_text(&server.host);
            port_entry_clone.set_text(&server.port.to_string());
            basedn_entry_clone.set_text(&server.base_dn);
            tls_check_clone.set_active(server.use_tls);
            starttls_check_clone.set_active(server.use_starttls);
        }
    });
    
    // Buttons
    let button_box = Box::new(Orientation::Horizontal, 6);
    button_box.set_halign(gtk4::Align::End);
    button_box.set_margin_top(12);
    
    let cancel_button = Button::with_label("Cancel");
    let save_button = Button::with_label("Save Changes");
    save_button.add_css_class("suggested-action");
    
    button_box.append(&cancel_button);
    button_box.append(&save_button);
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
    let config_clone = config.clone();
    
    save_button.connect_clicked(move |_| {
        let selected_idx = server_dropdown.selected() as usize;
        let name = name_entry.text().to_string();
        let host = host_entry.text().to_string();
        let base_dn = basedn_entry.text().to_string();
        
        if name.is_empty() || host.is_empty() || base_dn.is_empty() {
            status_clone.set_text("Please fill in all required fields");
            status_clone.add_css_class("error");
            return;
        }
        
        let server_type = match type_combo.active_id().as_ref().map(|s| s.as_str()) {
            Some("ad") => ServerType::ActiveDirectory,
            Some("ldap") => ServerType::GenericLDAP,
            _ => ServerType::GenericLDAP,
        };
        
        let port_text = port_entry.text().to_string();
        let port = match port_text.parse::<u16>() {
            Ok(p) => p,
            Err(_) => {
                status_clone.set_text("Invalid port number");
                status_clone.add_css_class("error");
                return;
            }
        };
        
        // Load config, update server, save
        match AppConfig::load(&config_path_clone) {
            Ok(mut config) => {
                if selected_idx < config.servers.len() {
                    config.servers[selected_idx] = ServerConfig {
                        name: name.clone(),
                        server_type,
                        host,
                        port,
                        use_tls: tls_check.is_active(),
                        use_starttls: starttls_check.is_active(),
                        base_dn,
                        bind_dn: config.servers[selected_idx].bind_dn.clone(),
                        verify_cert: config.servers[selected_idx].verify_cert,
                    };
                    
                    match config.save(&config_path_clone) {
                        Ok(_) => {
                            status_clone.set_text(&format!("Server '{}' updated successfully!", name));
                            status_clone.remove_css_class("error");
                            status_clone.add_css_class("success");
                            
                            on_server_edited();
                            
                            let window_clone2 = window_clone.clone();
                            glib::timeout_add_local(std::time::Duration::from_secs(1), move || {
                                window_clone2.close();
                                glib::ControlFlow::Break
                            });
                        }
                        Err(e) => {
                            status_clone.set_text(&format!("Failed to save: {}", e));
                            status_clone.add_css_class("error");
                        }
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
