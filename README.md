# LinuxADM - Active Directory Users and Computers for Linux

A cross-platform LDAP/Active Directory management tool built in Rust, designed to mirror the functionality of Windows' Active Directory Users and Computers (ADUC) tool.

> **⚠️ WORK-IN-PROGRESS**: This is not functional yet. Core functionality partially works, but some features are still in development. See the [Roadmap](#roadmap) section for details.

## Features

- **Multi-Server Support**: Connect to multiple Active Directory domain controllers and generic LDAP servers
- **Full CRUD Operations**: Create, read, update, and delete directory objects
- **Object Types Supported**:
  - Users (with password management)
  - Groups (security and distribution)
  - Computers
  - Organizational Units (OUs)
- **Active Directory Integration**: Full support for AD-specific features
  - User account control (enable/disable, password policies)
  - Group types and scopes
  - Computer account management
  - Password changes with AD encryption
- **Generic LDAP Support**: Works with standard LDAP servers (OpenLDAP, 389 Directory Server, etc.)
- **CLI Interface**: Command-line tools for scripting and automation
- **GUI Mode**: Modern GTK4/Libadwaita graphical interface with:
  - Three-pane layout (just like Windows ADUC)
  - Collapsible directory tree
  - Right-click context menus
  - Property editing dialogs
  - Full LDAP attribute viewing

## Installation

### Prerequisites

- Rust 1.70 or higher
- OpenSSL development libraries
- GTK4 >= 4.10 (for GUI mode)
- Libadwaita >= 0.7 (for GUI mode)

### Building from source

```bash
git clone https://github.com/coelacant1/LinuxADM.git
cd LinuxADM
cargo build --release
```

The binary will be available at `target/release/linuxadm`.

## Quick Start

### 1. Add a server configuration

For Active Directory:
```bash
linuxadm add-server \
  --name mydc \
  --server-type ad \
  --host dc.example.com \
  --base-dn "DC=example,DC=com" \
  --starttls
```

For generic LDAP:
```bash
linuxadm add-server \
  --name myldap \
  --server-type ldap \
  --host ldap.example.com \
  --port 389 \
  --base-dn "dc=example,dc=com"
```

### 2. List configured servers

```bash
linuxadm list-servers
```

### 3. GUI Mode (Recommended)

Launch the modern GTK4 GUI:
```bash
linuxadm gui --server mydc
```

Or select a server interactively:
```bash
linuxadm gui
```

The GUI provides:
- **Three-pane layout**: Directory tree, object list, and property viewer
- **Collapsible OU hierarchy**: Expand/collapse organizational units
- **Right-click context menus**: 
  - Edit properties (opens dedicated dialog)
  - Create new objects (User, Group, Computer, OU)
  - Manage group members
  - Reset passwords
  - Delete objects
- **Property editing**: Separate dialog windows for editing object properties
- **View all attributes**: See all LDAP attributes for any object
- **Mouse support**: Click, drag, resize panes
- **Modern design**: Native Libadwaita interface
- **Desktop integration**: Follows GNOME HIG

### 4. CLI Mode

For scripting and automation:
```bash
linuxadm connect --server mydc --username admin
```

Search for users:
```bash
linuxadm search \
  --server mydc \
  --username admin \
  --object-type user
```

Search for groups:
```bash
linuxadm search \
  --server mydc \
  --username admin \
  --object-type group
```

## Configuration

Configuration is stored in `~/.config/linuxadm/config.toml` by default.

Example configuration:
```toml
log_level = "info"

[[servers]]
name = "mydc"
server_type = "ActiveDirectory"
host = "dc.example.com"
port = 389
use_tls = false
use_starttls = true
base_dn = "DC=example,DC=com"
verify_cert = true

[[servers]]
name = "myldap"
server_type = "GenericLDAP"
host = "ldap.example.com"
port = 389
use_tls = false
use_starttls = false
base_dn = "dc=example,dc=com"
verify_cert = true
```

## Usage Examples

### User Management

Create a user:
```rust
use linuxadm::{ldap::LdapConnection, operations::UserOperations};

let connection = LdapConnection::connect(server_config, username, password).await?;
let mut user_ops = UserOperations::new(&mut connection);

user_ops.create_user(
    "OU=Users,DC=example,DC=com",
    "John Doe",
    "jdoe"
)?;
```

Change password:
```rust
use linuxadm::operations::PasswordOperations;

let mut pwd_ops = PasswordOperations::new(&mut connection);
pwd_ops.change_password("CN=John Doe,OU=Users,DC=example,DC=com", "NewPassword123!")?;
```

Enable/disable user:
```rust
user_ops.enable_user("CN=John Doe,OU=Users,DC=example,DC=com")?;
user_ops.disable_user("CN=John Doe,OU=Users,DC=example,DC=com")?;
```

### Group Management

Create a security group:
```rust
use linuxadm::operations::GroupOperations;

let mut group_ops = GroupOperations::new(&mut connection);
group_ops.create_group(
    "OU=Groups,DC=example,DC=com",
    "IT Team",
    "ITTeam",
    true  // security group
)?;
```

Add member to group:
```rust
group_ops.add_member(
    "CN=IT Team,OU=Groups,DC=example,DC=com",
    "CN=John Doe,OU=Users,DC=example,DC=com"
)?;
```

### Computer Management

Create a computer account:
```rust
use linuxadm::operations::ComputerOperations;

let mut computer_ops = ComputerOperations::new(&mut connection);
computer_ops.create_computer(
    "OU=Computers,DC=example,DC=com",
    "WORKSTATION01",
    "WORKSTATION01"
)?;
```

### Organizational Unit Management

Create an OU:
```rust
use linuxadm::operations::OUOperations;

let mut ou_ops = OUOperations::new(&mut connection);
ou_ops.create_ou("DC=example,DC=com", "Employees")?;
```

## Key Components

- **LdapConnection**: Manages LDAP connections with TLS/STARTTLS support
- **LdapClient**: High-level search and query operations
- **Operations**: CRUD operations for different object types
- **Models**: Strongly-typed representations of directory objects
- **GUI**: Modern GTK4/Libadwaita interface components

## Compatibility

### Active Directory
- Windows Server 2008 R2 and later
- Azure AD Domain Services
- Full support for AD-specific attributes and operations

### LDAP Servers
- OpenLDAP
- 389 Directory Server
- ApacheDS
- Any RFC 4511-compliant LDAP server

## Security Considerations

- Passwords are never logged or stored
- TLS/STARTTLS support for encrypted connections
- Certificate verification enabled by default
- Credentials are requested at runtime

## Roadmap

- [x] Core LDAP operations
- [x] User management
- [x] Group management
- [x] Computer account management
- [x] OU management
- [x] Password operations
- [x] Full GUI implementation (three-pane layout)
- [x] Collapsible directory tree
- [x] Context menus for all object types
- [x] Property viewing and editing dialogs
- [x] View all LDAP attributes
- [ ] Save property edits to LDAP
- [ ] Create new object dialogs
- [ ] Password reset dialog
- [ ] Group member management dialog
- [ ] Move object dialog
- [ ] Delete confirmation dialogs
- [ ] Bulk operations
- [ ] GPO management
- [ ] Schema inspection
- [ ] LDIF import/export
- [ ] Advanced search filters
- [ ] Audit logging

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## License

GNU Affero General Public License v3.0 or later (AGPL-3.0-or-later) - see LICENSE file for details.

## Acknowledgments

- Built with [ldap3](https://crates.io/crates/ldap3) for LDAP operations
- CLI powered by [clap](https://crates.io/crates/clap)
- GUI framework: [GTK4](https://gtk.org/) and [Libadwaita](https://gnome.pages.gitlab.gnome.org/libadwaita/)
