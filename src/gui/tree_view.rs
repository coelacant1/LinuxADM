use gtk4::prelude::*;
use gtk4::{ListBox, Label, Box, Orientation, Button};
use std::collections::HashMap;
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug, Clone)]
pub struct TreeNode {
    pub dn: String,
    pub display_name: String,
    pub icon: String,
    pub children: Vec<TreeNode>,
    pub is_expanded: bool,
}

impl TreeNode {
    pub fn new(dn: String, display_name: String, icon: String) -> Self {
        Self {
            dn,
            display_name,
            icon,
            children: Vec::new(),
            is_expanded: true,  // Default to expanded
        }
    }
    
    pub fn add_child(&mut self, child: TreeNode) {
        self.children.push(child);
    }
    
    pub fn find_node_mut(&mut self, dn: &str) -> Option<&mut TreeNode> {
        if self.dn == dn {
            return Some(self);
        }
        
        for child in &mut self.children {
            if let Some(node) = child.find_node_mut(dn) {
                return Some(node);
            }
        }
        
        None
    }
}

// Remove the GObject implementation - we'll use a simpler approach

/// Build a hierarchical tree from flat list of OUs
pub fn build_tree_from_ous(base_dn: &str, ous: Vec<crate::models::OrganizationalUnit>) -> TreeNode {
    let mut root = TreeNode::new(
        base_dn.to_string(),
        format!("{}", base_dn),
        "📁".to_string(),
    );
    
    // Create a map of DN to TreeNode, keeping them mutable
    let mut node_map: HashMap<String, TreeNode> = HashMap::new();
    
    // First, create nodes for all OUs
    for ou in &ous {
        let dn = ou.dn.as_str().to_string();
        let node = TreeNode::new(
            dn.clone(),
            format!("{}", ou.ou),
            "📁".to_string(),
        );
        node_map.insert(dn, node);
    }
    
    // Sort OUs by depth (number of commas) - deepest first
    let mut sorted_ous = ous.clone();
    sorted_ous.sort_by(|a, b| {
        let depth_a = b.dn.as_str().matches(',').count();
        let depth_b = a.dn.as_str().matches(',').count();
        depth_a.cmp(&depth_b)
    });
    
    // Process from deepest to shallowest
    for ou in sorted_ous {
        let dn = ou.dn.as_str();
        
        // Get parent DN
        if let Some(parent_dn) = get_parent_dn(dn) {
            // Remove the node from map
            if let Some(node) = node_map.remove(dn) {
                if parent_dn.eq_ignore_ascii_case(base_dn) {
                    // Direct child of root
                    root.add_child(node);
                } else if let Some(parent_node) = node_map.get_mut(&parent_dn) {
                    // Child of another OU
                    parent_node.add_child(node);
                } else {
                    // Parent not in our list, add to root
                    root.add_child(node);
                }
            }
        } else {
            // No parent, direct child of root
            if let Some(node) = node_map.remove(dn) {
                root.add_child(node);
            }
        }
    }
    
    // Add any remaining orphaned nodes to root
    for (_, node) in node_map {
        root.add_child(node);
    }
    
    root
}

/// Extract parent DN from a DN string
fn get_parent_dn(dn: &str) -> Option<String> {
    // Split by comma, skip first component
    let parts: Vec<&str> = dn.split(',').collect();
    if parts.len() > 1 {
        Some(parts[1..].join(","))
    } else {
        None
    }
}

/// Create tree view with collapsible nodes
pub fn create_tree_view() -> ListBox {
    let listbox = ListBox::new();
    listbox.add_css_class("navigation-sidebar");
    listbox.set_widget_name("tree-listbox");
    
    // Add right-click context menu support
    let gesture = gtk4::GestureClick::new();
    gesture.set_button(3); // Right mouse button
    
    gesture.connect_pressed(move |gesture, _n, x, y| {
        if let Some(widget) = gesture.widget() {
            if let Some(listbox) = widget.downcast_ref::<ListBox>() {
                // Try to find which row was clicked
                let row = listbox.row_at_y(y as i32);
                
                if let Some(row) = row {
                    // Get the DN from the row's child widget
                    if let Some(row_box) = row.child().and_downcast::<Box>() {
                        let dn = row_box.widget_name();
                        
                        // Create and show context menu for OU
                        let menu = crate::gui::context_menu::create_tree_context_menu();
                        menu.set_parent(listbox);
                        menu.set_pointing_to(Some(&gtk4::gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
                        
                        // Setup tree actions
                        setup_tree_actions(listbox, &dn.to_string());
                        
                        menu.popup();
                    }
                }
            }
        }
    });
    
    listbox.add_controller(gesture);
    
    listbox
}

/// Populate tree view with hierarchical data
pub fn populate_tree_view(listbox: &ListBox, tree: &TreeNode) {
    // Clear existing items
    while let Some(child) = listbox.first_child() {
        listbox.remove(&child);
    }
    
    // Wrap tree in Rc<RefCell<>> for shared mutable access
    let tree_rc = Rc::new(RefCell::new(tree.clone()));
    
    // Add root
    add_tree_node_to_listbox(listbox, tree, 0, tree_rc.clone());
}

fn add_tree_node_to_listbox(
    listbox: &ListBox, 
    node: &TreeNode, 
    depth: usize,
    tree_root: Rc<RefCell<TreeNode>>
) {
    let has_children = !node.children.is_empty();
    let is_root = depth == 0;
    
    // Create a horizontal box for the row
    let row_box = Box::new(Orientation::Horizontal, 4);
    
    // Indent based on depth - each level gets 24px more indentation to the right
    // depth 0 (root) = 4px, depth 1 = 28px, depth 2 = 52px, etc.
    let indent = if is_root { 4 } else { 4 + (depth * 24) };
    row_box.set_margin_start(indent as i32);
    
    // Set margins for better spacing
    row_box.set_margin_top(2);
    row_box.set_margin_bottom(2);
    
    // Add expand/collapse button if has children
    if has_children {
        let expand_icon = if node.is_expanded { "▼" } else { "▶" };
        let expand_btn = Button::with_label(expand_icon);
        expand_btn.add_css_class("flat");
        expand_btn.set_width_request(16);
        expand_btn.set_height_request(16);
        
        let node_dn = node.dn.clone();
        let listbox_clone = listbox.clone();
        let tree_clone = tree_root.clone();
        
        expand_btn.connect_clicked(move |_| {
            // Toggle expansion state
            if let Ok(mut tree) = tree_clone.try_borrow_mut() {
                if let Some(target_node) = tree.find_node_mut(&node_dn) {
                    target_node.is_expanded = !target_node.is_expanded;
                }
                // Repopulate the tree
                populate_tree_view(&listbox_clone, &tree);
            }
        });
        
        row_box.append(&expand_btn);
    } else {
        // Empty space for alignment (only for non-root nodes)
        if !is_root {
            let spacer = Label::new(Some(""));
            spacer.set_width_request(16);
            row_box.append(&spacer);
        }
    }
    
    // Add icon and label
    let icon_label = Label::new(Some(&node.icon));
    icon_label.set_margin_end(4);
    row_box.append(&icon_label);
    
    let name_label = Label::new(Some(&node.display_name));
    name_label.set_halign(gtk4::Align::Start);
    name_label.set_hexpand(true);
    name_label.set_xalign(0.0);
    name_label.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    
    // Make root node bold
    if is_root {
        name_label.add_css_class("heading");
    }
    
    row_box.append(&name_label);
    
    // Store DN as widget name for later retrieval
    row_box.set_widget_name(&node.dn);
    
    listbox.append(&row_box);
    
    // Add children only if expanded
    if node.is_expanded {
        for child in &node.children {
            add_tree_node_to_listbox(listbox, child, depth + 1, tree_root.clone());
        }
    }
}

/// Setup action handlers for tree context menu
fn setup_tree_actions(listbox: &ListBox, dn: &str) {
    // Get the root window
    let window = listbox.root().and_downcast::<gtk4::Window>();
    
    // Create action group
    let actions = gtk4::gio::SimpleActionGroup::new();
    
    // Properties action
    let properties_action = gtk4::gio::SimpleAction::new("properties", None);
    let dn_clone = dn.to_string();
    properties_action.connect_activate(move |_, _| {
        println!("Tree Properties clicked for: {}", dn_clone);
        // TODO: Load OU from LDAP and show properties dialog
    });
    actions.add_action(&properties_action);
    
    // New OU action
    let new_ou_action = gtk4::gio::SimpleAction::new("new_ou", None);
    let dn_clone = dn.to_string();
    new_ou_action.connect_activate(move |_, _| {
        println!("New OU clicked in: {}", dn_clone);
        // TODO: Implement new OU dialog
    });
    actions.add_action(&new_ou_action);
    
    // New User action
    let new_user_action = gtk4::gio::SimpleAction::new("new_user", None);
    let dn_clone = dn.to_string();
    new_user_action.connect_activate(move |_, _| {
        println!("New User clicked in: {}", dn_clone);
        // TODO: Implement new user dialog
    });
    actions.add_action(&new_user_action);
    
    // New Group action
    let new_group_action = gtk4::gio::SimpleAction::new("new_group", None);
    let dn_clone = dn.to_string();
    new_group_action.connect_activate(move |_, _| {
        println!("New Group clicked in: {}", dn_clone);
        // TODO: Implement new group dialog
    });
    actions.add_action(&new_group_action);
    
    // New Computer action
    let new_computer_action = gtk4::gio::SimpleAction::new("new_computer", None);
    let dn_clone = dn.to_string();
    new_computer_action.connect_activate(move |_, _| {
        println!("New Computer clicked in: {}", dn_clone);
        // TODO: Implement new computer dialog
    });
    actions.add_action(&new_computer_action);
    
    // Delete action
    let delete_action = gtk4::gio::SimpleAction::new("delete", None);
    let dn_clone = dn.to_string();
    delete_action.connect_activate(move |_, _| {
        println!("Delete OU clicked: {}", dn_clone);
        // TODO: Implement delete confirmation dialog
    });
    actions.add_action(&delete_action);
    
    // Insert the action group
    listbox.insert_action_group("tree", Some(&actions));
}
