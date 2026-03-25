use gtk4::prelude::*;
use gtk4::{PopoverMenu, gio};
use crate::models::DirectoryObject;

/// Create context menu for tree view (OU operations)
pub fn create_tree_context_menu() -> PopoverMenu {
    let menu = gio::Menu::new();
    
    // OU Operations
    menu.append(Some("Properties"), Some("tree.properties"));
    
    let new_section = gio::Menu::new();
    new_section.append(Some("New Organizational Unit"), Some("tree.new_ou"));
    new_section.append(Some("New User"), Some("tree.new_user"));
    new_section.append(Some("New Group"), Some("tree.new_group"));
    new_section.append(Some("New Computer"), Some("tree.new_computer"));
    
    menu.append_section(None, &new_section);
    menu.append(Some("Delete"), Some("tree.delete"));
    
    let popover = PopoverMenu::from_model(Some(&menu));
    popover
}

/// Create context menu for container (empty space in object list)
pub fn create_container_context_menu() -> PopoverMenu {
    let menu = gio::Menu::new();
    
    menu.append(Some("Properties"), Some("container.properties"));
    
    let new_section = gio::Menu::new();
    new_section.append(Some("New User"), Some("container.new_user"));
    new_section.append(Some("New Group"), Some("container.new_group"));
    new_section.append(Some("New Computer"), Some("container.new_computer"));
    new_section.append(Some("New Organizational Unit"), Some("container.new_ou"));
    
    menu.append_section(None, &new_section);
    
    let popover = PopoverMenu::from_model(Some(&menu));
    popover
}

/// Create context menu for object list (depends on object type)
pub fn create_object_context_menu(object_type: &str) -> PopoverMenu {
    let menu = gio::Menu::new();
    
    match object_type {
        "user" => {
            menu.append(Some("Edit Properties"), Some("obj.edit"));
            menu.append(Some("Reset Password"), Some("obj.reset_password"));
            menu.append(Some("Enable/Disable"), Some("obj.toggle_enabled"));
            menu.append(Some("Move to..."), Some("obj.move"));
            menu.append(Some("Delete"), Some("obj.delete"));
        }
        "group" => {
            menu.append(Some("Edit Properties"), Some("obj.edit"));
            menu.append(Some("Manage Members"), Some("obj.manage_members"));
            menu.append(Some("Move to..."), Some("obj.move"));
            menu.append(Some("Delete"), Some("obj.delete"));
        }
        "computer" => {
            menu.append(Some("Edit Properties"), Some("obj.edit"));
            menu.append(Some("Enable/Disable"), Some("obj.toggle_enabled"));
            menu.append(Some("Move to..."), Some("obj.move"));
            menu.append(Some("Delete"), Some("obj.delete"));
        }
        "ou" => {
            menu.append(Some("Edit Properties"), Some("obj.edit"));
            menu.append(Some("New User"), Some("obj.new_user"));
            menu.append(Some("New Group"), Some("obj.new_group"));
            menu.append(Some("New Computer"), Some("obj.new_computer"));
            menu.append(Some("New Organizational Unit"), Some("obj.new_ou"));
            menu.append(Some("Delete"), Some("obj.delete"));
        }
        _ => {
            menu.append(Some("Properties"), Some("obj.edit"));
        }
    }
    
    let popover = PopoverMenu::from_model(Some(&menu));
    popover
}

/// Get object type string from DirectoryObject
pub fn get_object_type(object: &DirectoryObject) -> &'static str {
    match object {
        DirectoryObject::User(_) => "user",
        DirectoryObject::Group(_) => "group",
        DirectoryObject::Computer(_) => "computer",
        DirectoryObject::OrganizationalUnit(_) => "ou",
    }
}
