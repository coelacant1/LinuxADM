use gtk4::prelude::*;
use gtk4::{Box, Orientation, Label, Entry, Button, DropDown, StringList, Window, ListBox, ColumnView};
use gtk4::glib;
use libadwaita as adw;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use crate::config::AppConfig;
use super::{add_server_dialog, edit_server_dialog, remove_server_dialog, server_dialog_connection};

pub fn show_server_dialog(
    parent: &adw::ApplicationWindow, 
    config: &AppConfig, 
    config_path: &PathBuf,
    tree_view: &ListBox,
    object_list: &ColumnView,
    connection_storage: &Arc<Mutex<Option<crate::ldap::LdapConnection>>>,
) {
    let window = Window::builder()
        .title("Connect to Server")
        .modal(true)
        .transient_for(parent)
        .default_width(450)
        .default_height(450)
        .build();
    
    build_dialog_content(&window, parent, config, config_path, tree_view, object_list, connection_storage);
    window.present();
}

fn build_dialog_content(
    window: &Window, 
    parent: &adw::ApplicationWindow, 
    config: &AppConfig,
    config_path: &PathBuf,
    tree_view: &ListBox,
    object_list: &ColumnView,
    connection_storage: &Arc<Mutex<Option<crate::ldap::LdapConnection>>>,
) {
    let content = Box::new(Orientation::Vertical, 12);
    content.set_margin_top(24);
    content.set_margin_bottom(24);
    content.set_margin_start(24);
    content.set_margin_end(24);
    
    if config.servers.is_empty() {
        let message = Label::new(Some(
            "No servers configured yet.\n\n\
             You can add a server using the button below."
        ));
        message.set_wrap(true);
        message.set_justify(gtk4::Justification::Left);
        content.append(&message);
        
        let button_box = Box::new(Orientation::Horizontal, 6);
        button_box.set_halign(gtk4::Align::End);
        button_box.set_margin_top(12);
        
        let add_server_button = Button::with_label("Add Server");
        add_server_button.add_css_class("suggested-action");
        
        let close_button = Button::with_label("Close");
        
        button_box.append(&add_server_button);
        button_box.append(&close_button);
        content.append(&button_box);
        
        let window_clone = window.clone();
        close_button.connect_clicked(move |_| {
            window_clone.close();
        });
        
        let parent_clone = parent.clone();
        let config_path_clone = config_path.clone();
        let window_clone = window.clone();
        let tree_clone = tree_view.clone();
        let object_list_clone = object_list.clone();
        let connection_clone = connection_storage.clone();
        
        add_server_button.connect_clicked(move |_| {
            let config_path_clone2 = config_path_clone.clone();
            let window_clone2 = window_clone.clone();
            let parent_clone2 = parent_clone.clone();
            let tree_clone2 = tree_clone.clone();
            let object_list_clone2 = object_list_clone.clone();
            let connection_clone2 = connection_clone.clone();
            
            add_server_dialog::show_add_server_dialog(&parent_clone, &config_path_clone, move || {
                if let Ok(new_config) = AppConfig::load(&config_path_clone2) {
                    build_dialog_content(&window_clone2, &parent_clone2, &new_config, &config_path_clone2, &tree_clone2, &object_list_clone2, &connection_clone2);
                }
            });
        });
    } else {
        let server_label = Label::new(Some("Server:"));
        server_label.set_halign(gtk4::Align::Start);
        content.append(&server_label);
        
        let server_list = StringList::new(&[]);
        for server in &config.servers {
            server_list.append(&format!("{} ({})", server.name, server.host));
        }
        
        let server_dropdown = DropDown::new(Some(server_list), Option::<gtk4::Expression>::None);
        server_dropdown.set_selected(0);
        content.append(&server_dropdown);
        
        let username_label = Label::new(Some("Username:"));
        username_label.set_halign(gtk4::Align::Start);
        username_label.set_margin_top(12);
        content.append(&username_label);
        
        let username_entry = Entry::new();
        username_entry.set_placeholder_text(Some("Enter username"));
        content.append(&username_entry);
        
        let password_label = Label::new(Some("Password:"));
        password_label.set_halign(gtk4::Align::Start);
        password_label.set_margin_top(12);
        content.append(&password_label);
        
        let password_entry = Entry::new();
        password_entry.set_placeholder_text(Some("Enter password"));
        password_entry.set_visibility(false);
        password_entry.set_input_purpose(gtk4::InputPurpose::Password);
        content.append(&password_entry);
        
        let status_label = Label::new(None);
        status_label.set_margin_top(12);
        content.append(&status_label);
        
        // Server management buttons
        let manage_box = Box::new(Orientation::Horizontal, 6);
        manage_box.set_margin_top(12);
        
        let manage_label = Label::new(Some("Manage servers:"));
        manage_label.add_css_class("dim-label");
        
        let add_server_link = Button::with_label("Add");
        add_server_link.add_css_class("link");
        
        let edit_server_link = Button::with_label("Edit");
        edit_server_link.add_css_class("link");
        
        let remove_server_link = Button::with_label("Remove");
        remove_server_link.add_css_class("link");
        
        manage_box.append(&manage_label);
        manage_box.append(&add_server_link);
        manage_box.append(&edit_server_link);
        manage_box.append(&remove_server_link);
        content.append(&manage_box);
        
        // Add server handler
        {
            let parent_clone = parent.clone();
            let config_path_clone = config_path.clone();
            let window_clone = window.clone();
            let tree_clone = tree_view.clone();
            let object_list_clone = object_list.clone();
            let connection_clone = connection_storage.clone();
            
            add_server_link.connect_clicked(move |_| {
                let config_path_clone2 = config_path_clone.clone();
                let window_clone2 = window_clone.clone();
                let parent_clone2 = parent_clone.clone();
                let tree_clone2 = tree_clone.clone();
                let object_list_clone2 = object_list_clone.clone();
                let connection_clone2 = connection_clone.clone();
                
                add_server_dialog::show_add_server_dialog(&parent_clone, &config_path_clone, move || {
                    if let Ok(new_config) = AppConfig::load(&config_path_clone2) {
                        build_dialog_content(&window_clone2, &parent_clone2, &new_config, &config_path_clone2, &tree_clone2, &object_list_clone2, &connection_clone2);
                    }
                });
            });
        }
        
        // Edit server handler
        {
            let parent_clone = parent.clone();
            let config_clone = config.clone();
            let config_path_clone = config_path.clone();
            let window_clone = window.clone();
            let tree_clone = tree_view.clone();
            let object_list_clone = object_list.clone();
            let connection_clone = connection_storage.clone();
            
            edit_server_link.connect_clicked(move |_| {
                let config_path_clone2 = config_path_clone.clone();
                let window_clone2 = window_clone.clone();
                let parent_clone2 = parent_clone.clone();
                let tree_clone2 = tree_clone.clone();
                let object_list_clone2 = object_list_clone.clone();
                let connection_clone2 = connection_clone.clone();
                
                edit_server_dialog::show_edit_server_dialog(&parent_clone, &config_clone, &config_path_clone, move || {
                    if let Ok(new_config) = AppConfig::load(&config_path_clone2) {
                        build_dialog_content(&window_clone2, &parent_clone2, &new_config, &config_path_clone2, &tree_clone2, &object_list_clone2, &connection_clone2);
                    }
                });
            });
        }
        
        // Remove server handler
        {
            let parent_clone = parent.clone();
            let config_clone = config.clone();
            let config_path_clone = config_path.clone();
            let window_clone = window.clone();
            let tree_clone = tree_view.clone();
            let object_list_clone = object_list.clone();
            let connection_clone = connection_storage.clone();
            
            remove_server_link.connect_clicked(move |_| {
                let config_path_clone2 = config_path_clone.clone();
                let window_clone2 = window_clone.clone();
                let parent_clone2 = parent_clone.clone();
                let tree_clone2 = tree_clone.clone();
                let object_list_clone2 = object_list_clone.clone();
                let connection_clone2 = connection_clone.clone();
                
                remove_server_dialog::show_remove_server_dialog(&parent_clone, &config_clone, &config_path_clone, move || {
                    if let Ok(new_config) = AppConfig::load(&config_path_clone2) {
                        build_dialog_content(&window_clone2, &parent_clone2, &new_config, &config_path_clone2, &tree_clone2, &object_list_clone2, &connection_clone2);
                    }
                });
            });
        }
        
        // Buttons
        let button_box = Box::new(Orientation::Horizontal, 6);
        button_box.set_halign(gtk4::Align::End);
        button_box.set_margin_top(12);
        
        let cancel_button = Button::with_label("Cancel");
        let connect_button = Button::with_label("Connect");
        connect_button.add_css_class("suggested-action");
        
        button_box.append(&cancel_button);
        button_box.append(&connect_button);
        content.append(&button_box);
        
        let window_clone = window.clone();
        cancel_button.connect_clicked(move |_| {
            window_clone.close();
        });
        
        let status_clone = status_label.clone();
        let username_clone = username_entry.clone();
        let password_clone = password_entry.clone();
        let server_dropdown_clone = server_dropdown.clone();
        let config_clone = config.clone();
        let window_clone = window.clone();
        let tree_clone = tree_view.clone();
        let object_list_clone = object_list.clone();
        let connection_clone = connection_storage.clone();
        
        connect_button.connect_clicked(move |_| {
            let username = username_clone.text().to_string();
            let password = password_clone.text().to_string();
            
            if username.is_empty() || password.is_empty() {
                status_clone.set_text("Please enter username and password");
                status_clone.add_css_class("error");
                return;
            }
            
            let selected_idx = server_dropdown_clone.selected() as usize;
            if selected_idx >= config_clone.servers.len() {
                status_clone.set_text("Invalid server selection");
                status_clone.add_css_class("error");
                return;
            }
            
            let server = config_clone.servers[selected_idx].clone();
            let server_name = server.name.clone();
            status_clone.set_text(&format!("Connecting to {}...", server_name));
            status_clone.remove_css_class("error");
            
            // Use separate connection handler
            server_dialog_connection::handle_connection(
                &status_clone,
                &window_clone,
                &tree_clone,
                &object_list_clone,
                &connection_clone,
                server,
                username,
                password,
            );
        });
    }
    
    window.set_child(Some(&content));
}
