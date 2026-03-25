use gtk4::prelude::*;
use gtk4::{Window, Dialog, ResponseType, Label, Entry, Grid};
use crate::models::DirectoryObject;

/// Show edit properties dialog for an object
pub fn show_edit_dialog(parent: &Window, object: &DirectoryObject) {
    let object_type = match object {
        DirectoryObject::User(_) => "User",
        DirectoryObject::Group(_) => "Group",
        DirectoryObject::Computer(_) => "Computer",
        DirectoryObject::OrganizationalUnit(_) => "Organizational Unit",
    };
    
    let dialog = Dialog::builder()
        .title(format!("Edit {} Properties", object_type))
        .transient_for(parent)
        .modal(true)
        .default_width(600)
        .default_height(500)
        .build();
    
    dialog.add_button("Cancel", ResponseType::Cancel);
    dialog.add_button("Save", ResponseType::Apply);
    
    let content_area = dialog.content_area();
    
    // Create scrolled window for form
    let scroll = gtk4::ScrolledWindow::new();
    scroll.set_vexpand(true);
    scroll.set_hexpand(true);
    scroll.set_margin_top(12);
    scroll.set_margin_bottom(12);
    scroll.set_margin_start(12);
    scroll.set_margin_end(12);
    
    match object {
        DirectoryObject::User(user) => {
            let form = create_user_edit_form(user);
            scroll.set_child(Some(&form));
        }
        DirectoryObject::Group(group) => {
            let form = create_group_edit_form(group);
            scroll.set_child(Some(&form));
        }
        DirectoryObject::Computer(computer) => {
            let form = create_computer_edit_form(computer);
            scroll.set_child(Some(&form));
        }
        DirectoryObject::OrganizationalUnit(ou) => {
            let form = create_ou_edit_form(ou);
            scroll.set_child(Some(&form));
        }
    }
    
    content_area.append(&scroll);
    
    dialog.connect_response(move |dialog, response| {
        match response {
            ResponseType::Apply => {
                // TODO: Save changes
                println!("Saving changes...");
            }
            _ => {}
        }
        dialog.close();
    });
    
    dialog.present();
}

fn create_user_edit_form(user: &crate::models::User) -> Grid {
    let grid = Grid::new();
    grid.set_row_spacing(12);
    grid.set_column_spacing(12);
    grid.set_margin_top(12);
    grid.set_margin_bottom(12);
    grid.set_margin_start(12);
    grid.set_margin_end(12);
    
    let mut row = 0;
    
    // Distinguished Name (read-only)
    add_form_row(&grid, row, "Distinguished Name:", user.dn.as_str(), false);
    row += 1;
    
    // Common Name
    add_form_row(&grid, row, "Common Name:", &user.cn, true);
    row += 1;
    
    // SAM Account Name
    if let Some(sam) = &user.sam_account_name {
        add_form_row(&grid, row, "Username (SAM):", sam, true);
        row += 1;
    }
    
    // User Principal Name
    if let Some(upn) = &user.user_principal_name {
        add_form_row(&grid, row, "User Principal Name:", upn, true);
        row += 1;
    }
    
    // Display Name
    if let Some(display) = &user.display_name {
        add_form_row(&grid, row, "Display Name:", display, true);
        row += 1;
    }
    
    // Given Name
    if let Some(given) = &user.given_name {
        add_form_row(&grid, row, "First Name:", given, true);
        row += 1;
    }
    
    // Surname
    if let Some(surname) = &user.surname {
        add_form_row(&grid, row, "Last Name:", surname, true);
        row += 1;
    }
    
    // Email
    if let Some(email) = &user.email {
        add_form_row(&grid, row, "Email:", email, true);
        row += 1;
    }
    
    // Telephone
    if let Some(tel) = &user.telephone_number {
        add_form_row(&grid, row, "Telephone:", tel, true);
        row += 1;
    }
    
    // Mobile
    if let Some(mobile) = &user.mobile {
        add_form_row(&grid, row, "Mobile:", mobile, true);
        row += 1;
    }
    
    // Description
    if let Some(desc) = &user.description {
        add_form_row(&grid, row, "Description:", desc, true);
        row += 1;
    }
    
    // Account Status
    let status_text = if user.enabled { "Enabled" } else { "Disabled" };
    add_form_row(&grid, row, "Account Status:", status_text, false);
    row += 1;
    
    // Home Directory
    if let Some(home_dir) = &user.home_directory {
        add_form_row(&grid, row, "Home Directory:", home_dir, true);
        row += 1;
    }
    
    // Home Drive
    if let Some(home_drive) = &user.home_drive {
        add_form_row(&grid, row, "Home Drive:", home_drive, true);
        row += 1;
    }
    
    // Profile Path
    if let Some(profile) = &user.profile_path {
        add_form_row(&grid, row, "Profile Path:", profile, true);
        row += 1;
    }
    
    // Script Path
    if let Some(script) = &user.script_path {
        add_form_row(&grid, row, "Logon Script:", script, true);
        row += 1;
    }
    
    grid
}

fn create_group_edit_form(group: &crate::models::Group) -> Grid {
    let grid = Grid::new();
    grid.set_row_spacing(12);
    grid.set_column_spacing(12);
    grid.set_margin_top(12);
    grid.set_margin_bottom(12);
    grid.set_margin_start(12);
    grid.set_margin_end(12);
    
    let mut row = 0;
    
    add_form_row(&grid, row, "Distinguished Name:", group.dn.as_str(), false);
    row += 1;
    
    add_form_row(&grid, row, "Common Name:", &group.cn, true);
    row += 1;
    
    if let Some(sam) = &group.sam_account_name {
        add_form_row(&grid, row, "Group Name (SAM):", sam, true);
        row += 1;
    }
    
    if let Some(desc) = &group.description {
        add_form_row(&grid, row, "Description:", desc, true);
        row += 1;
    }
    
    if let Some(email) = &group.email {
        add_form_row(&grid, row, "Email:", email, true);
        row += 1;
    }
    
    let scope = format!("{:?}", group.group_scope);
    add_form_row(&grid, row, "Group Scope:", &scope, false);
    row += 1;
    
    let gtype = format!("{:?}", group.group_type);
    add_form_row(&grid, row, "Group Type:", &gtype, false);
    
    grid
}

fn create_computer_edit_form(computer: &crate::models::Computer) -> Grid {
    let grid = Grid::new();
    grid.set_row_spacing(12);
    grid.set_column_spacing(12);
    grid.set_margin_top(12);
    grid.set_margin_bottom(12);
    grid.set_margin_start(12);
    grid.set_margin_end(12);
    
    let mut row = 0;
    
    add_form_row(&grid, row, "Distinguished Name:", computer.dn.as_str(), false);
    row += 1;
    
    add_form_row(&grid, row, "Computer Name:", &computer.cn, true);
    row += 1;
    
    if let Some(sam) = &computer.sam_account_name {
        add_form_row(&grid, row, "SAM Account Name:", sam, true);
        row += 1;
    }
    
    if let Some(dns) = &computer.dns_host_name {
        add_form_row(&grid, row, "DNS Name:", dns, true);
        row += 1;
    }
    
    if let Some(desc) = &computer.description {
        add_form_row(&grid, row, "Description:", desc, true);
        row += 1;
    }
    
    if let Some(location) = &computer.location {
        add_form_row(&grid, row, "Location:", location, true);
        row += 1;
    }
    
    if let Some(os) = &computer.operating_system {
        add_form_row(&grid, row, "Operating System:", os, false);
        row += 1;
    }
    
    if let Some(os_ver) = &computer.operating_system_version {
        add_form_row(&grid, row, "OS Version:", os_ver, false);
    }
    
    grid
}

fn create_ou_edit_form(ou: &crate::models::OrganizationalUnit) -> Grid {
    let grid = Grid::new();
    grid.set_row_spacing(12);
    grid.set_column_spacing(12);
    grid.set_margin_top(12);
    grid.set_margin_bottom(12);
    grid.set_margin_start(12);
    grid.set_margin_end(12);
    
    let mut row = 0;
    
    add_form_row(&grid, row, "Distinguished Name:", ou.dn.as_str(), false);
    row += 1;
    
    add_form_row(&grid, row, "OU Name:", &ou.ou, true);
    row += 1;
    
    if let Some(desc) = &ou.description {
        add_form_row(&grid, row, "Description:", desc, true);
        row += 1;
    }
    
    if let Some(street) = &ou.street {
        add_form_row(&grid, row, "Street:", street, true);
        row += 1;
    }
    
    if let Some(city) = &ou.city {
        add_form_row(&grid, row, "City:", city, true);
        row += 1;
    }
    
    if let Some(state) = &ou.state {
        add_form_row(&grid, row, "State:", state, true);
        row += 1;
    }
    
    if let Some(postal) = &ou.postal_code {
        add_form_row(&grid, row, "Postal Code:", postal, true);
        row += 1;
    }
    
    if let Some(country) = &ou.country {
        add_form_row(&grid, row, "Country:", country, true);
    }
    
    grid
}

fn add_form_row(grid: &Grid, row: i32, label_text: &str, value: &str, editable: bool) {
    let label = Label::new(Some(label_text));
    label.set_halign(gtk4::Align::End);
    label.set_valign(gtk4::Align::Center);
    label.add_css_class("dim-label");
    
    let entry = Entry::new();
    entry.set_text(value);
    entry.set_editable(editable);
    entry.set_hexpand(true);
    
    if !editable {
        entry.add_css_class("read-only");
    }
    
    grid.attach(&label, 0, row, 1, 1);
    grid.attach(&entry, 1, row, 1, 1);
}
