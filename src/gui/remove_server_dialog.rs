use gtk4::prelude::*;
use gtk4::{Box, Orientation, Label, Button, Window, ListBox};
use gtk4::glib;
use libadwaita as adw;
use std::path::PathBuf;

use crate::config::AppConfig;

pub fn show_remove_server_dialog<F>(parent: &adw::ApplicationWindow, config: &AppConfig, config_path: &PathBuf, on_server_removed: F)
where
    F: Fn() + 'static,
{
    let window = Window::builder()
        .title("Remove Server")
        .modal(true)
        .transient_for(parent)
        .default_width(450)
        .default_height(400)
        .build();
    
    let content = Box::new(Orientation::Vertical, 12);
    content.set_margin_top(24);
    content.set_margin_bottom(24);
    content.set_margin_start(24);
    content.set_margin_end(24);
    
    // Title
    let title = Label::new(Some("Remove Server"));
    title.add_css_class("title-2");
    content.append(&title);
    
    if config.servers.is_empty() {
        let message = Label::new(Some("No servers to remove."));
        message.add_css_class("dim-label");
        content.append(&message);
        
        let close_button = Button::with_label("Close");
        close_button.set_halign(gtk4::Align::End);
        close_button.set_margin_top(12);
        
        let window_clone = window.clone();
        close_button.connect_clicked(move |_| {
            window_clone.close();
        });
        
        content.append(&close_button);
    } else {
        let message = Label::new(Some("Select a server to remove:"));
        message.set_halign(gtk4::Align::Start);
        message.set_margin_bottom(12);
        content.append(&message);
        
        // Create list of servers
        let listbox = ListBox::new();
        listbox.add_css_class("boxed-list");
        
        for (idx, server) in config.servers.iter().enumerate() {
            let row_box = Box::new(Orientation::Vertical, 4);
            row_box.set_margin_top(8);
            row_box.set_margin_bottom(8);
            row_box.set_margin_start(12);
            row_box.set_margin_end(12);
            
            let name_label = Label::new(Some(&server.name));
            name_label.set_halign(gtk4::Align::Start);
            name_label.add_css_class("title-4");
            
            let details_label = Label::new(Some(&format!("{} - {}", server.host, server.base_dn)));
            details_label.set_halign(gtk4::Align::Start);
            details_label.add_css_class("dim-label");
            
            row_box.append(&name_label);
            row_box.append(&details_label);
            
            listbox.append(&row_box);
        }
        
        content.append(&listbox);
        
        // Status label
        let status_label = Label::new(None);
        status_label.set_margin_top(12);
        content.append(&status_label);
        
        // Buttons
        let button_box = Box::new(Orientation::Horizontal, 6);
        button_box.set_halign(gtk4::Align::End);
        button_box.set_margin_top(12);
        
        let cancel_button = Button::with_label("Cancel");
        let remove_button = Button::with_label("Remove Server");
        remove_button.add_css_class("destructive-action");
        
        button_box.append(&cancel_button);
        button_box.append(&remove_button);
        content.append(&button_box);
        
        // Connect signals
        let window_clone = window.clone();
        cancel_button.connect_clicked(move |_| {
            window_clone.close();
        });
        
        let window_clone = window.clone();
        let status_clone = status_label.clone();
        let config_path_clone = config_path.clone();
        let config_clone = config.clone();
        
        remove_button.connect_clicked(move |_| {
            if let Some(row) = listbox.selected_row() {
                let idx = row.index() as usize;
                
                if idx < config_clone.servers.len() {
                    let server_name = config_clone.servers[idx].name.clone();
                    
                    // Load config, remove server, save
                    match AppConfig::load(&config_path_clone) {
                        Ok(mut config) => {
                            if idx < config.servers.len() {
                                config.servers.remove(idx);
                                
                                match config.save(&config_path_clone) {
                                    Ok(_) => {
                                        status_clone.set_text(&format!("Server '{}' removed successfully!", server_name));
                                        status_clone.add_css_class("success");
                                        
                                        // Notify parent
                                        on_server_removed();
                                        
                                        // Close after short delay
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
                        }
                        Err(e) => {
                            status_clone.set_text(&format!("Failed to load config: {}", e));
                            status_clone.add_css_class("error");
                        }
                    }
                }
            } else {
                status_clone.set_text("Please select a server to remove");
                status_clone.add_css_class("error");
            }
        });
    }
    
    window.set_child(Some(&content));
    window.present();
}
