use gtk4::prelude::*;
use gtk4::{Application, Box, Orientation, Paned, ScrolledWindow};
use gtk4::glib;
use libadwaita as adw;
use adw::prelude::*;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use crate::config::AppConfig;
use super::{server_dialog, tree_view, object_list, property_view};

pub struct MainWindow {
    window: adw::ApplicationWindow,
    connection: Arc<Mutex<Option<crate::ldap::LdapConnection>>>,
}

impl MainWindow {
    pub fn new(app: &Application, config: AppConfig, server: Option<String>) -> adw::ApplicationWindow {
        // Get config path
        let config_path = dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("linuxadm")
            .join("config.toml");
        
        // Create connection storage
        let connection_storage: Arc<Mutex<Option<crate::ldap::LdapConnection>>> = Arc::new(Mutex::new(None));
        
        // Create header bar
        let header_bar = adw::HeaderBar::new();
        header_bar.set_show_end_title_buttons(true);
        
        // Add server connection button
        let connect_button = gtk4::Button::with_label("Connect to Server");
        header_bar.pack_start(&connect_button);
        
        // Create main paned view (three columns)
        let main_paned = Paned::new(Orientation::Horizontal);
        let right_paned = Paned::new(Orientation::Horizontal);
        
        // Left: Tree view (directory structure)
        let tree_scroll = ScrolledWindow::new();
        tree_scroll.set_min_content_width(250);
        tree_scroll.set_vexpand(true);
        tree_scroll.set_hexpand(true);
        tree_scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);  // Disable horizontal scrolling
        let tree = tree_view::create_tree_view();
        tree_scroll.set_child(Some(&tree));
        
        // Center: Object list (ColumnView)
        let list_scroll = ScrolledWindow::new();
        list_scroll.set_min_content_width(350);
        list_scroll.set_vexpand(true);
        list_scroll.set_hexpand(true);
        let object_list_widget = object_list::create_object_list();
        list_scroll.set_child(Some(&object_list_widget));
        
        // Right: Property view
        let property_view = property_view::create_property_view();
        property_view.set_min_content_width(300);
        property_view.set_vexpand(true);
        property_view.set_hexpand(true);
        
        // Connect selection handler for object list
        let property_view_clone = property_view.clone();
        if let Some(model) = object_list_widget.model() {
            if let Some(selection) = model.downcast_ref::<gtk4::SingleSelection>() {
                selection.connect_selected_notify(move |sel| {
                    // Only update if we have a valid selection
                    if sel.selected() != u32::MAX {
                        if let Some(item) = sel.selected_item() {
                            if let Some(boxed) = item.downcast_ref::<glib::BoxedAnyObject>() {
                                let obj_item: std::cell::Ref<object_list::ObjectListItem> = boxed.borrow();
                                property_view::update_property_view(&property_view_clone, &obj_item.object);
                            }
                        }
                    }
                });
            }
        }
        
        // Arrange panes
        right_paned.set_start_child(Some(&list_scroll));
        right_paned.set_end_child(Some(&property_view));
        right_paned.set_position(450);
        right_paned.set_resize_start_child(true);
        right_paned.set_resize_end_child(true);
        right_paned.set_shrink_start_child(false);
        right_paned.set_shrink_end_child(false);
        right_paned.set_wide_handle(true);
        right_paned.set_vexpand(true);
        right_paned.set_hexpand(true);
        
        main_paned.set_start_child(Some(&tree_scroll));
        main_paned.set_end_child(Some(&right_paned));
        main_paned.set_position(250);
        main_paned.set_resize_start_child(true);
        main_paned.set_resize_end_child(true);
        main_paned.set_shrink_start_child(false);
        main_paned.set_shrink_end_child(false);
        main_paned.set_wide_handle(true);
        main_paned.set_vexpand(true);
        main_paned.set_hexpand(true);
        
        // Create main box with header and content
        let main_box = Box::new(Orientation::Vertical, 0);
        main_box.append(&header_bar);
        main_box.append(&main_paned);
        
        // Create window
        let window = adw::ApplicationWindow::builder()
            .application(app)
            .title("LinuxADM - Active Directory Management")
            .default_width(1200)
            .default_height(700)
            .build();
        
        // Set content AFTER building
        window.set_content(Some(&main_box));
        
        // Connect signals
        let window_clone = window.clone();
        let config_clone = config.clone();
        let config_path_clone = config_path.clone();
        let tree_clone = tree.clone();
        let object_list_clone = object_list_widget.clone();
        let connection_clone = connection_storage.clone();
        connect_button.connect_clicked(move |_| {
            server_dialog::show_server_dialog(
                &window_clone, 
                &config_clone, 
                &config_path_clone, 
                &tree_clone,
                &object_list_clone,
                &connection_clone,
            );
        });
        
        // If server is specified, show connection dialog immediately
        if server.is_some() {
            server_dialog::show_server_dialog(
                &window, 
                &config, 
                &config_path, 
                &tree,
                &object_list_widget,
                &connection_storage,
            );
        }
        
        window
    }
    
    pub fn present(&self) {
        self.window.present();
    }
}
