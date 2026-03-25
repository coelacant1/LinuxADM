use gtk4::prelude::*;
use gtk4::{ColumnView, ColumnViewColumn, Label, Box, Orientation, SingleSelection, SignalListItemFactory, ListItem, SortListModel, CustomSorter};
use gtk4::glib;
use gtk4::gio;
use crate::models::DirectoryObject;
use std::cell::RefCell;
use std::rc::Rc;
use std::cmp::Ordering;

#[derive(Debug, Clone, glib::Boxed)]
#[boxed_type(name = "DirectoryObjectBoxed")]
pub struct DirectoryObjectBoxed(pub Rc<RefCell<DirectoryObject>>);

#[derive(Debug, Clone)]
pub struct ObjectListItem {
    pub icon: String,
    pub name: String,
    pub obj_type: String,
    pub enabled: String,
    pub created: String,
    pub modified: String,
    pub object: DirectoryObject,
}

impl ObjectListItem {
    pub fn from_object(obj: DirectoryObject) -> Self {
        let (icon, name, obj_type, enabled, created, modified) = match &obj {
            DirectoryObject::User(user) => {
                let name = user.sam_account_name.as_ref()
                    .unwrap_or(&user.cn).clone();
                let enabled = if user.enabled { "Yes" } else { "No" }.to_string();
                let created = user.created.as_ref().map(|s| s.clone()).unwrap_or_else(|| "-".to_string());
                let modified = user.modified.as_ref().map(|s| s.clone()).unwrap_or_else(|| "-".to_string());
                ("👤".to_string(), name, "User".to_string(), enabled, created, modified)
            }
            DirectoryObject::Group(group) => {
                let name = group.sam_account_name.as_ref()
                    .unwrap_or(&group.cn).clone();
                let created = group.created.as_ref().map(|s| s.clone()).unwrap_or_else(|| "-".to_string());
                let modified = group.modified.as_ref().map(|s| s.clone()).unwrap_or_else(|| "-".to_string());
                ("👥".to_string(), name, "Group".to_string(), "N/A".to_string(), created, modified)
            }
            DirectoryObject::Computer(computer) => {
                let name = computer.sam_account_name.as_ref()
                    .unwrap_or(&computer.cn).clone();
                let enabled = if computer.enabled { "Yes" } else { "No" }.to_string();
                let created = computer.created.as_ref().map(|s| s.clone()).unwrap_or_else(|| "-".to_string());
                let modified = computer.modified.as_ref().map(|s| s.clone()).unwrap_or_else(|| "-".to_string());
                ("💻".to_string(), name, "Computer".to_string(), enabled, created, modified)
            }
            DirectoryObject::OrganizationalUnit(ou) => {
                let created = ou.created.as_ref().map(|s| s.clone()).unwrap_or_else(|| "-".to_string());
                let modified = ou.modified.as_ref().map(|s| s.clone()).unwrap_or_else(|| "-".to_string());
                ("📁".to_string(), ou.ou.clone(), "OU".to_string(), "N/A".to_string(), created, modified)
            }
        };
        
        Self {
            icon,
            name,
            obj_type,
            enabled,
            created,
            modified,
            object: obj,
        }
    }
}

pub struct ObjectListView {
    pub column_view: ColumnView,
    pub selection_model: SingleSelection,
    pub store: gio::ListStore,
    pub sort_model: SortListModel,
}

impl ObjectListView {
    pub fn new() -> Self {
        let store = gio::ListStore::new::<glib::BoxedAnyObject>();
        
        // Create sort model with no sorter initially (GTK will auto-create one from column sorters)
        let no_sorter: Option<gtk4::Sorter> = None;
        let sort_model = SortListModel::new(Some(store.clone()), no_sorter);
        
        let selection_model = SingleSelection::new(Some(sort_model.clone()));
        selection_model.set_autoselect(false);
        let column_view = ColumnView::new(Some(selection_model.clone()));
        
        // Name column
        let name_factory = SignalListItemFactory::new();
        name_factory.connect_setup(move |_, list_item| {
            let list_item = list_item.downcast_ref::<ListItem>().unwrap();
            let row = Box::new(Orientation::Horizontal, 4);
            let icon_label = Label::new(None);
            let name_label = Label::new(None);
            name_label.set_xalign(0.0);
            row.append(&icon_label);
            row.append(&name_label);
            list_item.set_child(Some(&row));
        });
        
        name_factory.connect_bind(move |_, list_item| {
            let list_item = list_item.downcast_ref::<ListItem>().unwrap();
            let item = list_item.item().and_downcast::<glib::BoxedAnyObject>().unwrap();
            let obj_item: std::cell::Ref<ObjectListItem> = item.borrow();
            
            let row = list_item.child().and_downcast::<Box>().unwrap();
            let icon_label = row.first_child().and_downcast::<Label>().unwrap();
            let name_label = row.last_child().and_downcast::<Label>().unwrap();
            
            icon_label.set_text(&obj_item.icon);
            name_label.set_text(&obj_item.name);
        });
        
        let name_col = ColumnViewColumn::new(Some("Name"), Some(name_factory));
        name_col.set_expand(true);
        name_col.set_resizable(true);
        
        // Add sorter for name column
        let name_sorter = CustomSorter::new(move |obj1, obj2| {
            let item1 = obj1.downcast_ref::<glib::BoxedAnyObject>().unwrap();
            let item2 = obj2.downcast_ref::<glib::BoxedAnyObject>().unwrap();
            let obj1_item: std::cell::Ref<ObjectListItem> = item1.borrow();
            let obj2_item: std::cell::Ref<ObjectListItem> = item2.borrow();
            
            match obj1_item.name.to_lowercase().cmp(&obj2_item.name.to_lowercase()) {
                Ordering::Less => gtk4::Ordering::Smaller,
                Ordering::Equal => gtk4::Ordering::Equal,
                Ordering::Greater => gtk4::Ordering::Larger,
            }
        });
        name_col.set_sorter(Some(&name_sorter));
        
        column_view.append_column(&name_col);
        
        // Type column
        let type_factory = SignalListItemFactory::new();
        type_factory.connect_setup(move |_, list_item| {
            let list_item = list_item.downcast_ref::<ListItem>().unwrap();
            let label = Label::new(None);
            label.set_xalign(0.0);
            list_item.set_child(Some(&label));
        });
        
        type_factory.connect_bind(move |_, list_item| {
            let list_item = list_item.downcast_ref::<ListItem>().unwrap();
            let item = list_item.item().and_downcast::<glib::BoxedAnyObject>().unwrap();
            let obj_item: std::cell::Ref<ObjectListItem> = item.borrow();
            let label = list_item.child().and_downcast::<Label>().unwrap();
            label.set_text(&obj_item.obj_type);
        });
        
        let type_col = ColumnViewColumn::new(Some("Type"), Some(type_factory));
        type_col.set_resizable(true);
        
        // Add sorter for type column
        let type_sorter = CustomSorter::new(move |obj1, obj2| {
            let item1 = obj1.downcast_ref::<glib::BoxedAnyObject>().unwrap();
            let item2 = obj2.downcast_ref::<glib::BoxedAnyObject>().unwrap();
            let obj1_item: std::cell::Ref<ObjectListItem> = item1.borrow();
            let obj2_item: std::cell::Ref<ObjectListItem> = item2.borrow();
            
            match obj1_item.obj_type.cmp(&obj2_item.obj_type) {
                Ordering::Less => gtk4::Ordering::Smaller,
                Ordering::Equal => gtk4::Ordering::Equal,
                Ordering::Greater => gtk4::Ordering::Larger,
            }
        });
        type_col.set_sorter(Some(&type_sorter));
        
        column_view.append_column(&type_col);
        
        // Enabled column
        let enabled_factory = SignalListItemFactory::new();
        enabled_factory.connect_setup(move |_, list_item| {
            let list_item = list_item.downcast_ref::<ListItem>().unwrap();
            let label = Label::new(None);
            label.set_xalign(0.0);
            list_item.set_child(Some(&label));
        });
        
        enabled_factory.connect_bind(move |_, list_item| {
            let list_item = list_item.downcast_ref::<ListItem>().unwrap();
            let item = list_item.item().and_downcast::<glib::BoxedAnyObject>().unwrap();
            let obj_item: std::cell::Ref<ObjectListItem> = item.borrow();
            let label = list_item.child().and_downcast::<Label>().unwrap();
            label.set_text(&obj_item.enabled);
        });
        
        let enabled_col = ColumnViewColumn::new(Some("Enabled"), Some(enabled_factory));
        enabled_col.set_resizable(true);
        column_view.append_column(&enabled_col);
        
        // Created column
        let created_factory = SignalListItemFactory::new();
        created_factory.connect_setup(move |_, list_item| {
            let list_item = list_item.downcast_ref::<ListItem>().unwrap();
            let label = Label::new(None);
            label.set_xalign(0.0);
            list_item.set_child(Some(&label));
        });
        
        created_factory.connect_bind(move |_, list_item| {
            let list_item = list_item.downcast_ref::<ListItem>().unwrap();
            let item = list_item.item().and_downcast::<glib::BoxedAnyObject>().unwrap();
            let obj_item: std::cell::Ref<ObjectListItem> = item.borrow();
            let label = list_item.child().and_downcast::<Label>().unwrap();
            label.set_text(&obj_item.created);
        });
        
        let created_col = ColumnViewColumn::new(Some("Created"), Some(created_factory));
        created_col.set_resizable(true);
        
        // Add sorter for created column
        let created_sorter = CustomSorter::new(move |obj1, obj2| {
            let item1 = obj1.downcast_ref::<glib::BoxedAnyObject>().unwrap();
            let item2 = obj2.downcast_ref::<glib::BoxedAnyObject>().unwrap();
            let obj1_item: std::cell::Ref<ObjectListItem> = item1.borrow();
            let obj2_item: std::cell::Ref<ObjectListItem> = item2.borrow();
            
            match obj1_item.created.cmp(&obj2_item.created) {
                Ordering::Less => gtk4::Ordering::Smaller,
                Ordering::Equal => gtk4::Ordering::Equal,
                Ordering::Greater => gtk4::Ordering::Larger,
            }
        });
        created_col.set_sorter(Some(&created_sorter));
        
        column_view.append_column(&created_col);
        
        // Modified column
        let modified_factory = SignalListItemFactory::new();
        modified_factory.connect_setup(move |_, list_item| {
            let list_item = list_item.downcast_ref::<ListItem>().unwrap();
            let label = Label::new(None);
            label.set_xalign(0.0);
            list_item.set_child(Some(&label));
        });
        
        modified_factory.connect_bind(move |_, list_item| {
            let list_item = list_item.downcast_ref::<ListItem>().unwrap();
            let item = list_item.item().and_downcast::<glib::BoxedAnyObject>().unwrap();
            let obj_item: std::cell::Ref<ObjectListItem> = item.borrow();
            let label = list_item.child().and_downcast::<Label>().unwrap();
            label.set_text(&obj_item.modified);
        });
        
        let modified_col = ColumnViewColumn::new(Some("Modified"), Some(modified_factory));
        modified_col.set_resizable(true);
        
        // Add sorter for modified column
        let modified_sorter = CustomSorter::new(move |obj1, obj2| {
            let item1 = obj1.downcast_ref::<glib::BoxedAnyObject>().unwrap();
            let item2 = obj2.downcast_ref::<glib::BoxedAnyObject>().unwrap();
            let obj1_item: std::cell::Ref<ObjectListItem> = item1.borrow();
            let obj2_item: std::cell::Ref<ObjectListItem> = item2.borrow();
            
            match obj1_item.modified.cmp(&obj2_item.modified) {
                Ordering::Less => gtk4::Ordering::Smaller,
                Ordering::Equal => gtk4::Ordering::Equal,
                Ordering::Greater => gtk4::Ordering::Larger,
            }
        });
        modified_col.set_sorter(Some(&modified_sorter));
        
        column_view.append_column(&modified_col);
        
        // Connect column view sorter to sort model
        column_view.set_enable_rubberband(false);
        sort_model.set_sorter(column_view.sorter().as_ref());
        
        // Add right-click context menu support
        let gesture = gtk4::GestureClick::new();
        gesture.set_button(3); // Right mouse button
        
        let selection_clone = selection_model.clone();
        gesture.connect_pressed(move |gesture, _n, x, y| {
            if let Some(widget) = gesture.widget() {
                if let Some(column_view) = widget.downcast_ref::<ColumnView>() {
                    // Check if an item is selected
                    if let Some(selected) = selection_clone.selected_item() {
                        if let Some(boxed) = selected.downcast_ref::<glib::BoxedAnyObject>() {
                            let item: std::cell::Ref<ObjectListItem> = boxed.borrow();
                            let obj_type = crate::gui::context_menu::get_object_type(&item.object);
                            
                            // Create and show object-specific context menu
                            let menu = crate::gui::context_menu::create_object_context_menu(obj_type);
                            menu.set_parent(column_view);
                            menu.set_pointing_to(Some(&gtk4::gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
                            
                            // Clone the object for the action handlers
                            let object_clone = item.object.clone();
                            
                            // Connect action handlers
                            setup_object_actions(column_view, &object_clone);
                            
                            menu.popup();
                        }
                    } else {
                        // No item selected - show generic container context menu
                        let menu = crate::gui::context_menu::create_container_context_menu();
                        menu.set_parent(column_view);
                        menu.set_pointing_to(Some(&gtk4::gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
                        
                        // Setup generic container actions
                        setup_container_actions(column_view);
                        
                        menu.popup();
                    }
                }
            }
        });
        
        column_view.add_controller(gesture);
        
        Self {
            column_view,
            selection_model,
            store,
            sort_model,
        }
    }
    
    pub fn populate(&self, objects: Vec<DirectoryObject>) {
        self.store.remove_all();
        
        for obj in objects {
            let item = ObjectListItem::from_object(obj);
            self.store.append(&glib::BoxedAnyObject::new(item));
        }
    }
    
    pub fn get_selected_object(&self) -> Option<DirectoryObject> {
        let selected = self.selection_model.selected_item()?;
        let boxed = selected.downcast::<glib::BoxedAnyObject>().ok()?;
        let item: std::cell::Ref<ObjectListItem> = boxed.borrow();
        Some(item.object.clone())
    }
}

// Backwards compatibility functions
pub fn create_object_list() -> ColumnView {
    let view = ObjectListView::new();
    view.column_view
}

pub fn populate_object_list(column_view: &ColumnView, objects: Vec<DirectoryObject>) {
    // Get the model from column_view
    if let Some(model) = column_view.model() {
        if let Some(selection) = model.downcast_ref::<SingleSelection>() {
            // Check if it's a SortListModel
            if let Some(sort_model) = selection.model().and_downcast::<SortListModel>() {
                if let Some(store) = sort_model.model().and_downcast::<gio::ListStore>() {
                    store.remove_all();
                    
                    for obj in objects {
                        let item = ObjectListItem::from_object(obj);
                        store.append(&glib::BoxedAnyObject::new(item));
                    }
                }
            }
            // Fallback to direct ListStore if no SortListModel
            else if let Some(store) = selection.model().and_downcast::<gio::ListStore>() {
                store.remove_all();
                
                for obj in objects {
                    let item = ObjectListItem::from_object(obj);
                    store.append(&glib::BoxedAnyObject::new(item));
                }
            }
        }
    }
}

/// Setup action handlers for object context menu
fn setup_object_actions(column_view: &ColumnView, object: &DirectoryObject) {
    // Get the root window
    let window = column_view.root().and_downcast::<gtk4::Window>();
    
    // Create action group
    let actions = gio::SimpleActionGroup::new();
    
    // Edit action
    let edit_action = gio::SimpleAction::new("edit", None);
    let object_clone = object.clone();
    let window_clone = window.clone();
    edit_action.connect_activate(move |_, _| {
        if let Some(ref win) = window_clone {
            crate::gui::edit_dialog::show_edit_dialog(win, &object_clone);
        }
    });
    actions.add_action(&edit_action);
    
    // Reset password action (for users)
    if matches!(object, DirectoryObject::User(_)) {
        let reset_pwd_action = gio::SimpleAction::new("reset_password", None);
        reset_pwd_action.connect_activate(move |_, _| {
            println!("Reset password clicked");
            // TODO: Implement password reset dialog
        });
        actions.add_action(&reset_pwd_action);
        
        let toggle_enabled_action = gio::SimpleAction::new("toggle_enabled", None);
        toggle_enabled_action.connect_activate(move |_, _| {
            println!("Toggle enabled clicked");
            // TODO: Implement toggle enabled
        });
        actions.add_action(&toggle_enabled_action);
    }
    
    // Manage members action (for groups)
    if matches!(object, DirectoryObject::Group(_)) {
        let manage_members_action = gio::SimpleAction::new("manage_members", None);
        manage_members_action.connect_activate(move |_, _| {
            println!("Manage members clicked");
            // TODO: Implement member management dialog
        });
        actions.add_action(&manage_members_action);
    }
    
    // Move action
    let move_action = gio::SimpleAction::new("move", None);
    move_action.connect_activate(move |_, _| {
        println!("Move clicked");
        // TODO: Implement move dialog
    });
    actions.add_action(&move_action);
    
    // Delete action
    let delete_action = gio::SimpleAction::new("delete", None);
    delete_action.connect_activate(move |_, _| {
        println!("Delete clicked");
        // TODO: Implement delete confirmation dialog
    });
    actions.add_action(&delete_action);
    
    // Insert the action group
    column_view.insert_action_group("obj", Some(&actions));
}

/// Setup action handlers for container context menu (when clicking on empty space)
fn setup_container_actions(column_view: &ColumnView) {
    // Get the root window
    let window = column_view.root().and_downcast::<gtk4::Window>();
    
    // Create action group
    let actions = gio::SimpleActionGroup::new();
    
    // New User action
    let new_user_action = gio::SimpleAction::new("new_user", None);
    new_user_action.connect_activate(move |_, _| {
        println!("New User clicked");
        // TODO: Implement new user dialog
    });
    actions.add_action(&new_user_action);
    
    // New Group action
    let new_group_action = gio::SimpleAction::new("new_group", None);
    new_group_action.connect_activate(move |_, _| {
        println!("New Group clicked");
        // TODO: Implement new group dialog
    });
    actions.add_action(&new_group_action);
    
    // New Computer action
    let new_computer_action = gio::SimpleAction::new("new_computer", None);
    new_computer_action.connect_activate(move |_, _| {
        println!("New Computer clicked");
        // TODO: Implement new computer dialog
    });
    actions.add_action(&new_computer_action);
    
    // New OU action
    let new_ou_action = gio::SimpleAction::new("new_ou", None);
    new_ou_action.connect_activate(move |_, _| {
        println!("New OU clicked");
        // TODO: Implement new OU dialog
    });
    actions.add_action(&new_ou_action);
    
    // Properties action (shows properties of current OU)
    let properties_action = gio::SimpleAction::new("properties", None);
    properties_action.connect_activate(move |_, _| {
        println!("Container Properties clicked");
        // TODO: Get current OU from tree selection and show properties
    });
    actions.add_action(&properties_action);
    
    // Insert the action group
    column_view.insert_action_group("container", Some(&actions));
}
