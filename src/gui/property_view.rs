use gtk4::prelude::*;
use gtk4::{Grid, Label, Frame, ScrolledWindow, Box, Orientation, Button, Viewport};
use crate::models::DirectoryObject;

pub fn create_property_view() -> ScrolledWindow {
    let scroll = ScrolledWindow::new();
    scroll.set_vexpand(true);
    scroll.set_hexpand(true);
    scroll.set_widget_name("property-scroll");
    
    let vbox = Box::new(Orientation::Vertical, 0);
    
    let frame = Frame::new(Some("Properties"));
    frame.set_widget_name("property-frame");
    
    let grid = Grid::new();
    grid.set_margin_top(12);
    grid.set_margin_bottom(12);
    grid.set_margin_start(12);
    grid.set_margin_end(12);
    grid.set_row_spacing(8);
    grid.set_column_spacing(12);
    grid.set_widget_name("property-grid");
    
    let label = Label::new(Some("Select an object to view properties"));
    label.add_css_class("dim-label");
    grid.attach(&label, 0, 0, 2, 1);
    
    frame.set_child(Some(&grid));
    vbox.append(&frame);
    
    // Add "View All Properties" button at the bottom
    let button_box = Box::new(Orientation::Horizontal, 6);
    button_box.set_margin_top(6);
    button_box.set_margin_bottom(6);
    button_box.set_margin_start(6);
    button_box.set_margin_end(6);
    button_box.set_halign(gtk4::Align::Center);
    button_box.set_widget_name("property-button-box");
    
    let all_props_button = Button::with_label("View All Attributes");
    all_props_button.set_widget_name("view-all-button");
    all_props_button.set_visible(false); // Hidden by default
    button_box.append(&all_props_button);
    
    vbox.append(&button_box);
    
    scroll.set_child(Some(&vbox));
    scroll
}

pub fn update_property_view(scroll: &ScrolledWindow, object: &DirectoryObject) {
    // ScrolledWindow automatically creates a Viewport, so we need to get the actual child
    let vbox = if let Some(child) = scroll.child() {
        // Check if it's a Viewport first (more common)
        if let Some(viewport) = child.downcast_ref::<Viewport>() {
            // Get the actual child from the viewport
            if let Some(vbox_child) = viewport.child() {
                if let Some(b) = vbox_child.downcast_ref::<Box>() {
                    b.clone()
                } else {
                    eprintln!("Error: Viewport child is not a Box widget");
                    return;
                }
            } else {
                eprintln!("Error: Viewport has no child");
                return;
            }
        } else if let Some(b) = child.downcast_ref::<Box>() {
            // Try to get Box directly (in case there's no viewport)
            b.clone()
        } else {
            eprintln!("Error: ScrolledWindow child is neither Box nor Viewport");
            return;
        }
    } else {
        eprintln!("Error: Property view has no child widget yet");
        return;
    };
    
    // Get the frame (first child of vbox)
    let frame = match vbox.first_child() {
        Some(child) => match child.downcast::<Frame>() {
            Ok(f) => f,
            Err(_) => {
                eprintln!("Error: First child of vbox is not a Frame");
                return;
            }
        },
        None => {
            eprintln!("Error: vbox has no children");
            return;
        }
    };
    
    let grid = match frame.child() {
        Some(child) => match child.downcast::<Grid>() {
            Ok(g) => g,
            Err(_) => {
                eprintln!("Error: Frame child is not a Grid");
                return;
            }
        },
        None => {
            eprintln!("Error: Frame has no child");
            return;
        }
    };
    
    // Get the button box (second child of vbox)
    let button_box = match vbox.last_child() {
        Some(child) => match child.downcast::<Box>() {
            Ok(b) => b,
            Err(_) => {
                eprintln!("Error: Last child of vbox is not a Box");
                return;
            }
        },
        None => {
            eprintln!("Error: vbox has no last child");
            return;
        }
    };
    
    // Get the "View All" button and clear any existing handlers
    if let Some(view_all_btn) = button_box.first_child().and_then(|c| c.downcast::<Button>().ok()) {
        view_all_btn.set_visible(true);
        
        // Disconnect all previous signal handlers to avoid multiple dialogs
        while let Some(handler_id) = view_all_btn.first_child() {
            // This is a workaround - we'll recreate the button instead
            break;
        }
        
        // Remove old button and create new one to clear handlers
        button_box.remove(&view_all_btn);
        let new_button = Button::with_label("View All Attributes");
        new_button.set_widget_name("view-all-button");
        new_button.set_visible(true);
        
        // Store object data for the button callback
        let object_clone = object.clone();
        new_button.connect_clicked(move |btn| {
            show_all_properties_dialog(btn, &object_clone);
        });
        
        button_box.append(&new_button);
    }
    
    // Clear existing content
    while let Some(child) = grid.first_child() {
        grid.remove(&child);
    }
    
    let mut row = 0;
    
    match object {
        DirectoryObject::User(user) => {
            add_property_row(&grid, row, "Type:", "User");
            row += 1;
            
            add_property_row(&grid, row, "CN:", &user.cn);
            row += 1;
            
            if let Some(sam) = &user.sam_account_name {
                add_property_row(&grid, row, "Username:", sam);
                row += 1;
            }
            
            if let Some(upn) = &user.user_principal_name {
                add_property_row(&grid, row, "UPN:", upn);
                row += 1;
            }
            
            if let Some(display) = &user.display_name {
                add_property_row(&grid, row, "Display Name:", display);
                row += 1;
            }
            
            if let Some(email) = &user.email {
                add_property_row(&grid, row, "Email:", email);
                row += 1;
            }
            
            add_property_row(&grid, row, "Enabled:", if user.enabled { "Yes" } else { "No" });
            row += 1;
            
            if let Some(created) = &user.created {
                add_property_row(&grid, row, "Created:", created);
                row += 1;
            }
            
            if let Some(modified) = &user.modified {
                add_property_row(&grid, row, "Modified:", modified);
                row += 1;
            }
            
            if let Some(desc) = &user.description {
                add_property_row(&grid, row, "Description:", desc);
                row += 1;
            }
            
            add_property_row(&grid, row, "DN:", user.dn.as_str());
        }
        DirectoryObject::Group(group) => {
            add_property_row(&grid, row, "Type:", "Group");
            row += 1;
            
            add_property_row(&grid, row, "CN:", &group.cn);
            row += 1;
            
            if let Some(sam) = &group.sam_account_name {
                add_property_row(&grid, row, "Group Name:", sam);
                row += 1;
            }
            
            let scope = match group.group_scope {
                crate::models::group::GroupScope::DomainLocal => "Domain Local",
                crate::models::group::GroupScope::Global => "Global",
                crate::models::group::GroupScope::Universal => "Universal",
            };
            add_property_row(&grid, row, "Scope:", scope);
            row += 1;
            
            let gtype = match group.group_type {
                crate::models::group::GroupType::Security => "Security",
                crate::models::group::GroupType::Distribution => "Distribution",
            };
            add_property_row(&grid, row, "Type:", gtype);
            row += 1;
            
            if let Some(email) = &group.email {
                add_property_row(&grid, row, "Email:", email);
                row += 1;
            }
            
            if let Some(created) = &group.created {
                add_property_row(&grid, row, "Created:", created);
                row += 1;
            }
            
            if let Some(modified) = &group.modified {
                add_property_row(&grid, row, "Modified:", modified);
                row += 1;
            }
            
            if let Some(desc) = &group.description {
                add_property_row(&grid, row, "Description:", desc);
                row += 1;
            }
            
            add_property_row(&grid, row, "Members:", &group.members.len().to_string());
            row += 1;
            
            add_property_row(&grid, row, "DN:", group.dn.as_str());
        }
        DirectoryObject::Computer(computer) => {
            add_property_row(&grid, row, "Type:", "Computer");
            row += 1;
            
            add_property_row(&grid, row, "CN:", &computer.cn);
            row += 1;
            
            if let Some(sam) = &computer.sam_account_name {
                add_property_row(&grid, row, "Computer Name:", sam);
                row += 1;
            }
            
            if let Some(dns) = &computer.dns_host_name {
                add_property_row(&grid, row, "DNS Name:", dns);
                row += 1;
            }
            
            if let Some(os) = &computer.operating_system {
                add_property_row(&grid, row, "OS:", os);
                row += 1;
            }
            
            if let Some(version) = &computer.operating_system_version {
                add_property_row(&grid, row, "OS Version:", version);
                row += 1;
            }
            
            add_property_row(&grid, row, "Enabled:", if computer.enabled { "Yes" } else { "No" });
            row += 1;
            
            if let Some(created) = &computer.created {
                add_property_row(&grid, row, "Created:", created);
                row += 1;
            }
            
            if let Some(modified) = &computer.modified {
                add_property_row(&grid, row, "Modified:", modified);
                row += 1;
            }
            
            if let Some(desc) = &computer.description {
                add_property_row(&grid, row, "Description:", desc);
                row += 1;
            }
            
            add_property_row(&grid, row, "DN:", computer.dn.as_str());
        }
        DirectoryObject::OrganizationalUnit(ou) => {
            add_property_row(&grid, row, "Type:", "Organizational Unit");
            row += 1;
            
            add_property_row(&grid, row, "OU:", &ou.ou);
            row += 1;
            
            if let Some(created) = &ou.created {
                add_property_row(&grid, row, "Created:", created);
                row += 1;
            }
            
            if let Some(modified) = &ou.modified {
                add_property_row(&grid, row, "Modified:", modified);
                row += 1;
            }
            
            if let Some(desc) = &ou.description {
                add_property_row(&grid, row, "Description:", desc);
                row += 1;
            }
            
            if let Some(city) = &ou.city {
                add_property_row(&grid, row, "City:", city);
                row += 1;
            }
            
            if let Some(state) = &ou.state {
                add_property_row(&grid, row, "State:", state);
                row += 1;
            }
            
            if let Some(country) = &ou.country {
                add_property_row(&grid, row, "Country:", country);
                row += 1;
            }
            
            add_property_row(&grid, row, "DN:", ou.dn.as_str());
        }
    }
}

fn add_property_row(grid: &Grid, row: i32, key: &str, value: &str) {
    let key_label = Label::new(Some(key));
    key_label.set_halign(gtk4::Align::End);
    key_label.set_valign(gtk4::Align::Start);
    key_label.add_css_class("dim-label");
    
    let value_label = Label::new(Some(value));
    value_label.set_halign(gtk4::Align::Start);
    value_label.set_valign(gtk4::Align::Start);
    value_label.set_selectable(true);
    value_label.set_wrap(true);
    value_label.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
    value_label.set_hexpand(true);
    value_label.set_xalign(0.0);
    
    grid.attach(&key_label, 0, row, 1, 1);
    grid.attach(&value_label, 1, row, 1, 1);
}

fn show_all_properties_dialog(button: &Button, object: &DirectoryObject) {
    use gtk4::{Window, Dialog, ResponseType, TextView, TextBuffer};
    use libadwaita as adw;
    
    // Get the parent window
    let parent = button.root().and_downcast::<Window>();
    
    let dialog = Dialog::builder()
        .title("All Attributes")
        .modal(true)
        .default_width(700)
        .default_height(600)
        .build();
    
    if let Some(p) = parent {
        dialog.set_transient_for(Some(&p));
    }
    
    dialog.add_button("Close", ResponseType::Close);
    
    let content_area = dialog.content_area();
    
    let scroll = ScrolledWindow::new();
    scroll.set_vexpand(true);
    scroll.set_hexpand(true);
    scroll.set_margin_top(12);
    scroll.set_margin_bottom(12);
    scroll.set_margin_start(12);
    scroll.set_margin_end(12);
    
    let text_view = TextView::new();
    text_view.set_editable(false);
    text_view.set_cursor_visible(false);
    text_view.set_monospace(true);
    text_view.set_wrap_mode(gtk4::WrapMode::Word);
    text_view.set_margin_top(6);
    text_view.set_margin_bottom(6);
    text_view.set_margin_start(6);
    text_view.set_margin_end(6);
    
    let buffer = text_view.buffer();
    let properties_text = format_all_properties(object);
    buffer.set_text(&properties_text);
    
    scroll.set_child(Some(&text_view));
    content_area.append(&scroll);
    
    dialog.connect_response(|dialog, _| {
        dialog.close();
    });
    
    dialog.present();
}

fn format_all_properties(object: &DirectoryObject) -> String {
    let mut output = String::new();
    
    match object {
        DirectoryObject::User(user) => {
            output.push_str("=== USER OBJECT ===\n\n");
            output.push_str("== Parsed Properties ==\n\n");
            output.push_str(&format!("Distinguished Name: {}\n", user.dn.as_str()));
            output.push_str(&format!("CN: {}\n", user.cn));
            if let Some(v) = &user.sam_account_name { output.push_str(&format!("sAMAccountName: {}\n", v)); }
            if let Some(v) = &user.user_principal_name { output.push_str(&format!("userPrincipalName: {}\n", v)); }
            if let Some(v) = &user.display_name { output.push_str(&format!("Display Name: {}\n", v)); }
            if let Some(v) = &user.given_name { output.push_str(&format!("Given Name: {}\n", v)); }
            if let Some(v) = &user.surname { output.push_str(&format!("Surname: {}\n", v)); }
            if let Some(v) = &user.email { output.push_str(&format!("Email: {}\n", v)); }
            if let Some(v) = &user.telephone_number { output.push_str(&format!("Telephone: {}\n", v)); }
            if let Some(v) = &user.mobile { output.push_str(&format!("Mobile: {}\n", v)); }
            if let Some(v) = &user.description { output.push_str(&format!("Description: {}\n", v)); }
            output.push_str(&format!("Enabled: {}\n", user.enabled));
            output.push_str(&format!("Password Never Expires: {}\n", user.password_never_expires));
            output.push_str(&format!("Must Change Password: {}\n", user.must_change_password));
            output.push_str(&format!("Cannot Change Password: {}\n", user.cannot_change_password));
            output.push_str(&format!("Account Locked: {}\n", user.account_locked));
            if let Some(v) = &user.home_directory { output.push_str(&format!("Home Directory: {}\n", v)); }
            if let Some(v) = &user.home_drive { output.push_str(&format!("Home Drive: {}\n", v)); }
            if let Some(v) = &user.profile_path { output.push_str(&format!("Profile Path: {}\n", v)); }
            if let Some(v) = &user.script_path { output.push_str(&format!("Script Path: {}\n", v)); }
            if let Some(v) = &user.created { output.push_str(&format!("Created: {}\n", v)); }
            if let Some(v) = &user.modified { output.push_str(&format!("Modified: {}\n", v)); }
            if !user.member_of.is_empty() {
                output.push_str(&format!("\nMember Of ({}):\n", user.member_of.len()));
                for member in &user.member_of {
                    output.push_str(&format!("  - {}\n", member.as_str()));
                }
            }
            
            // Show all raw LDAP attributes
            if !user.raw_attributes.is_empty() {
                output.push_str("\n\n== All LDAP Attributes ==\n\n");
                let mut sorted_attrs: Vec<_> = user.raw_attributes.iter().collect();
                sorted_attrs.sort_by_key(|(k, _)| k.as_str());
                
                for (attr_name, values) in sorted_attrs {
                    if values.len() == 1 {
                        output.push_str(&format!("{}: {}\n", attr_name, values[0]));
                    } else if !values.is_empty() {
                        output.push_str(&format!("{} ({} values):\n", attr_name, values.len()));
                        for val in values {
                            output.push_str(&format!("  - {}\n", val));
                        }
                    }
                }
            }
        }
        DirectoryObject::Group(group) => {
            output.push_str("=== GROUP OBJECT ===\n\n");
            output.push_str("== Parsed Properties ==\n\n");
            output.push_str(&format!("Distinguished Name: {}\n", group.dn.as_str()));
            output.push_str(&format!("CN: {}\n", group.cn));
            if let Some(v) = &group.sam_account_name { output.push_str(&format!("sAMAccountName: {}\n", v)); }
            output.push_str(&format!("Group Scope: {:?}\n", group.group_scope));
            output.push_str(&format!("Group Type: {:?}\n", group.group_type));
            if let Some(v) = &group.email { output.push_str(&format!("Email: {}\n", v)); }
            if let Some(v) = &group.description { output.push_str(&format!("Description: {}\n", v)); }
            if let Some(v) = &group.created { output.push_str(&format!("Created: {}\n", v)); }
            if let Some(v) = &group.modified { output.push_str(&format!("Modified: {}\n", v)); }
            if !group.members.is_empty() {
                output.push_str(&format!("\nMembers ({}):\n", group.members.len()));
                for member in &group.members {
                    output.push_str(&format!("  - {}\n", member.as_str()));
                }
            }
            if !group.member_of.is_empty() {
                output.push_str(&format!("\nMember Of ({}):\n", group.member_of.len()));
                for member in &group.member_of {
                    output.push_str(&format!("  - {}\n", member.as_str()));
                }
            }
            
            // Show all raw LDAP attributes
            if !group.raw_attributes.is_empty() {
                output.push_str("\n\n== All LDAP Attributes ==\n\n");
                let mut sorted_attrs: Vec<_> = group.raw_attributes.iter().collect();
                sorted_attrs.sort_by_key(|(k, _)| k.as_str());
                
                for (attr_name, values) in sorted_attrs {
                    if values.len() == 1 {
                        output.push_str(&format!("{}: {}\n", attr_name, values[0]));
                    } else if !values.is_empty() {
                        output.push_str(&format!("{} ({} values):\n", attr_name, values.len()));
                        for val in values {
                            output.push_str(&format!("  - {}\n", val));
                        }
                    }
                }
            }
        }
        DirectoryObject::Computer(computer) => {
            output.push_str("=== COMPUTER OBJECT ===\n\n");
            output.push_str("== Parsed Properties ==\n\n");
            output.push_str(&format!("Distinguished Name: {}\n", computer.dn.as_str()));
            output.push_str(&format!("CN: {}\n", computer.cn));
            if let Some(v) = &computer.sam_account_name { output.push_str(&format!("sAMAccountName: {}\n", v)); }
            if let Some(v) = &computer.dns_host_name { output.push_str(&format!("DNS Host Name: {}\n", v)); }
            if let Some(v) = &computer.operating_system { output.push_str(&format!("Operating System: {}\n", v)); }
            if let Some(v) = &computer.operating_system_version { output.push_str(&format!("OS Version: {}\n", v)); }
            if let Some(v) = &computer.description { output.push_str(&format!("Description: {}\n", v)); }
            output.push_str(&format!("Enabled: {}\n", computer.enabled));
            if let Some(v) = &computer.location { output.push_str(&format!("Location: {}\n", v)); }
            if let Some(v) = &computer.managed_by { output.push_str(&format!("Managed By: {}\n", v.as_str())); }
            if !computer.service_principal_names.is_empty() {
                output.push_str(&format!("Service Principal Names ({}):\n", computer.service_principal_names.len()));
                for spn in &computer.service_principal_names {
                    output.push_str(&format!("  - {}\n", spn));
                }
            }
            if let Some(v) = &computer.created { output.push_str(&format!("Created: {}\n", v)); }
            if let Some(v) = &computer.modified { output.push_str(&format!("Modified: {}\n", v)); }
            if let Some(v) = &computer.last_logon { output.push_str(&format!("Last Logon: {}\n", v)); }
            if !computer.member_of.is_empty() {
                output.push_str(&format!("\nMember Of ({}):\n", computer.member_of.len()));
                for member in &computer.member_of {
                    output.push_str(&format!("  - {}\n", member.as_str()));
                }
            }
            
            // Show all raw LDAP attributes
            if !computer.raw_attributes.is_empty() {
                output.push_str("\n\n== All LDAP Attributes ==\n\n");
                let mut sorted_attrs: Vec<_> = computer.raw_attributes.iter().collect();
                sorted_attrs.sort_by_key(|(k, _)| k.as_str());
                
                for (attr_name, values) in sorted_attrs {
                    if values.len() == 1 {
                        output.push_str(&format!("{}: {}\n", attr_name, values[0]));
                    } else if !values.is_empty() {
                        output.push_str(&format!("{} ({} values):\n", attr_name, values.len()));
                        for val in values {
                            output.push_str(&format!("  - {}\n", val));
                        }
                    }
                }
            }
        }
        DirectoryObject::OrganizationalUnit(ou) => {
            output.push_str("=== ORGANIZATIONAL UNIT ===\n\n");
            output.push_str("== Parsed Properties ==\n\n");
            output.push_str(&format!("Distinguished Name: {}\n", ou.dn.as_str()));
            output.push_str(&format!("OU: {}\n", ou.ou));
            if let Some(v) = &ou.description { output.push_str(&format!("Description: {}\n", v)); }
            if let Some(v) = &ou.managed_by { output.push_str(&format!("Managed By: {}\n", v.as_str())); }
            if let Some(v) = &ou.street { output.push_str(&format!("Street: {}\n", v)); }
            if let Some(v) = &ou.city { output.push_str(&format!("City: {}\n", v)); }
            if let Some(v) = &ou.state { output.push_str(&format!("State: {}\n", v)); }
            if let Some(v) = &ou.postal_code { output.push_str(&format!("Postal Code: {}\n", v)); }
            if let Some(v) = &ou.country { output.push_str(&format!("Country: {}\n", v)); }
            if let Some(v) = &ou.created { output.push_str(&format!("Created: {}\n", v)); }
            if let Some(v) = &ou.modified { output.push_str(&format!("Modified: {}\n", v)); }
            
            // Show all raw LDAP attributes
            if !ou.raw_attributes.is_empty() {
                output.push_str("\n\n== All LDAP Attributes ==\n\n");
                let mut sorted_attrs: Vec<_> = ou.raw_attributes.iter().collect();
                sorted_attrs.sort_by_key(|(k, _)| k.as_str());
                
                for (attr_name, values) in sorted_attrs {
                    if values.len() == 1 {
                        output.push_str(&format!("{}: {}\n", attr_name, values[0]));
                    } else if !values.is_empty() {
                        output.push_str(&format!("{} ({} values):\n", attr_name, values.len()));
                        for val in values {
                            output.push_str(&format!("  - {}\n", val));
                        }
                    }
                }
            }
        }
    }
    
    output
}
