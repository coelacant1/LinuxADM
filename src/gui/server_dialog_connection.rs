// Connection handler
use gtk4::glib;
use gtk4::{Label, Window, ListBox, ColumnView};
use gtk4::prelude::*;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};

pub fn handle_connection(
    status: &Label,
    window: &Window,
    tree_view: &ListBox,
    object_list: &ColumnView,
    connection_storage: &Arc<Mutex<Option<crate::ldap::LdapConnection>>>,
    server: crate::config::ServerConfig,
    username: String,
    password: String,
) {
    let status_clone = status.clone();
    let window_clone = window.clone();
    let tree_clone = tree_view.clone();
    let object_list_clone = object_list.clone();
    let connection_storage_clone = connection_storage.clone();
    
    // Create a standard Rust channel
    let (tx, rx) = mpsc::channel();
    
    // Spawn completely separate OS thread (no tokio, no runtime)
    std::thread::spawn(move || {
        // Call synchronous LDAP connection directly
        let result = crate::ldap::LdapConnection::connect_sync(server, &username, &password);
        
        // Send result back
        let _ = tx.send(result);
    });
    
    // Poll the channel from GTK main loop
    glib::timeout_add_local(std::time::Duration::from_millis(100), move || {
        match rx.try_recv() {
            Ok(result) => {
                // Got result, update UI
                match result {
                    Ok(mut connection) => {
                        status_clone.set_text("Connected! Loading OUs...");
                        status_clone.remove_css_class("error");
                        status_clone.add_css_class("success");
                        
                        let base_dn = connection.get_base_dn().to_string();
                        
                        // Search for OUs
                        match connection.search_ous() {
                            Ok(ous) => {
                                let ou_count = ous.len();
                                
                                // Build hierarchical tree
                                let tree = crate::gui::tree_view::build_tree_from_ous(&base_dn, ous);
                                
                                // Populate tree view
                                crate::gui::tree_view::populate_tree_view(&tree_clone, &tree);
                                
                                // Store connection for later use
                                if let Ok(mut storage) = connection_storage_clone.lock() {
                                    *storage = Some(connection);
                                }
                                
                                // Set up tree row selection handler
                                setup_tree_selection_handler(&tree_clone, &object_list_clone, &connection_storage_clone);
                                
                                status_clone.set_text(&format!("Connected! Loaded {} OUs", ou_count));
                            }
                            Err(e) => {
                                status_clone.set_text(&format!("Connected but failed to load OUs: {}", e));
                            }
                        }
                        
                        let win = window_clone.clone();
                        glib::timeout_add_local_once(std::time::Duration::from_secs(2), move || {
                            win.close();
                        });
                    }
                    Err(e) => {
                        status_clone.set_text(&format!("Connection failed: {}", e));
                        status_clone.add_css_class("error");
                    }
                }
                glib::ControlFlow::Break // Stop polling
            }
            Err(mpsc::TryRecvError::Empty) => {
                // Not ready yet, keep polling
                glib::ControlFlow::Continue
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                // Thread died
                status_clone.set_text("Connection thread failed");
                status_clone.add_css_class("error");
                glib::ControlFlow::Break
            }
        }
    });
}

fn setup_tree_selection_handler(
    tree_view: &ListBox,
    object_list: &ColumnView,
    connection_storage: &Arc<Mutex<Option<crate::ldap::LdapConnection>>>,
) {
    let object_list_clone = object_list.clone();
    let connection_storage_clone = connection_storage.clone();
    
    tree_view.connect_row_selected(move |_, row| {
        if let Some(row) = row {
            // Get the box widget from the row (it's now a Box, not a Label)
            if let Some(row_box) = row.child().and_then(|w| w.downcast::<gtk4::Box>().ok()) {
                // Get the DN from the widget name
                let dn = row_box.widget_name();
                let dn_str = dn.as_str();
                
                // Fetch objects in separate thread
                let object_list_clone2 = object_list_clone.clone();
                let connection_storage_clone2 = connection_storage_clone.clone();
                let dn_owned = dn_str.to_string();
                
                let (tx, rx) = mpsc::channel();
                
                std::thread::spawn(move || {
                    let result = if let Ok(mut storage) = connection_storage_clone2.lock() {
                        if let Some(ref mut conn) = *storage {
                            conn.search_objects_in_container(&dn_owned)
                        } else {
                            Err(anyhow::anyhow!("No active connection"))
                        }
                    } else {
                        Err(anyhow::anyhow!("Failed to access connection"))
                    };
                    let _ = tx.send(result);
                });
                
                // Poll for results
                glib::timeout_add_local(std::time::Duration::from_millis(100), move || {
                    match rx.try_recv() {
                        Ok(result) => {
                            match result {
                                Ok(objects) => {
                                    crate::gui::object_list::populate_object_list(&object_list_clone2, objects);
                                }
                                Err(e) => {
                                    eprintln!("Failed to load objects: {}", e);
                                }
                            }
                            glib::ControlFlow::Break
                        }
                        Err(mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
                        Err(mpsc::TryRecvError::Disconnected) => glib::ControlFlow::Break,
                    }
                });
            }
        }
    });
}
