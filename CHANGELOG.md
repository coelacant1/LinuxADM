# Changelog

All notable changes to LinuxADM will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2025-11-17

### Added - Initial Release

#### Core LDAP Functionality
- Multi-server configuration management (Active Directory and generic LDAP)
- Secure LDAP connections with TLS and STARTTLS support
- Certificate verification for secure connections
- Connection pooling and timeout handling
- Distinguished Name (DN) parsing and validation
- LDAP search with advanced filters

#### Object Management
- User account operations (create, read, update, delete)
- Group management (security and distribution groups)
- Computer account management
- Organizational Unit (OU) operations
- Password operations with Active Directory encryption support
- User account control (enable/disable accounts)
- Group membership management

#### CLI Interface
- Server configuration commands (`add-server`, `list-servers`, `remove-server`)
- Interactive server selection
- Connection management with credential prompts
- Object search by type (users, groups, computers, OUs)
- Debug logging support

#### GUI Interface (GTK4/Libadwaita)
- Three-pane layout (directory tree, object list, property viewer)
- Collapsible directory tree with expand/collapse buttons
- Right-click context menus for:
  - Tree view (OUs) - Properties, Create objects, Delete
  - Object list - Edit, Delete, Type-specific actions
  - Empty space - Create new objects, View container properties
- Property editing dialogs for all object types:
  - User properties (username, email, phone, home directory, shell, etc.)
  - Group properties (name, description, scope, type)
  - Computer properties (name, DNS hostname, location, OS information)
  - OU properties (name, description, postal address fields)
- View all LDAP attributes feature for any object
- Server management dialogs (add, edit, remove servers)
- Connection dialog with credential input
- Modern Libadwaita design following GNOME HIG
- Desktop integration with native look and feel

#### Configuration
- TOML-based configuration file (`~/.config/linuxadm/config.toml`)
- Multiple server profiles
- Per-server TLS/STARTTLS settings
- Configurable base DN and connection parameters
- Logging level configuration

#### Developer Features
- Comprehensive error handling with `anyhow` and `thiserror`
- Async/await support with Tokio runtime
- Modular architecture with separation of concerns
- Type-safe LDAP attribute handling
- Extensive inline documentation

### Fixed
- Tree selection now properly updates middle pane
- Multiple dialog windows no longer open on repeated clicks
- Horizontal scrollbar disabled in tree view for cleaner UI
- Widget structure compatibility with GTK4 viewports
- All LDAP attributes now captured and displayed correctly

### Known Limitations
- Property edits are displayed but not yet saved to LDAP
- Object creation dialogs not yet implemented
- Password reset dialog not yet implemented
- Group member management dialog not yet implemented
- Delete confirmation dialogs not yet implemented
- Bulk operations not yet supported

## [Unreleased]

### Planned Features
- Save property edits to LDAP backend
- Create new object dialogs (User, Group, Computer, OU)
- Password reset dialog with validation
- Group member management dialog
- Move object functionality
- Delete confirmation dialogs
- Bulk operations for multiple objects
- GPO (Group Policy Object) management
- Schema inspection tools
- LDIF import/export functionality
- Advanced search filters and saved searches
- Audit logging for all operations
