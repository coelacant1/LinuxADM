# Development Guide

## Setting Up Development Environment

### Prerequisites

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install OpenSSL development libraries
# Ubuntu/Debian
sudo apt-get install libssl-dev pkg-config

# Fedora/RHEL
sudo dnf install openssl-devel

# macOS
brew install openssl
```

### Clone and Build

```bash
git clone https://github.com/coelacant1/LinuxADM.git
cd LinuxADM
cargo build
```

### Running Tests

```bash
cargo test
```

### Running with Debug Logging

```bash
RUST_LOG=debug cargo run -- connect --server mydc --username admin
```

## Project Structure

### Core Modules

- **config/**: Server configuration and settings management
- **ldap/**: LDAP protocol implementation
  - `connection.rs`: Connection handling with TLS support
  - `client.rs`: High-level LDAP client operations
  - `search.rs`: Search utilities and filters
- **models/**: Domain models for directory objects (User, Group, Computer, OU)
- **operations/**: Business logic for CRUD operations
- **gui/**: GTK4/Libadwaita graphical user interface

### Adding New Features

1. **New Object Type**:
   - Add model in `src/models/`
   - Add parsing logic in `ldap/client.rs`
   - Add operations in `src/operations/`
   - Update CLI commands in `main.rs`

2. **New Operation**:
   - Add method to appropriate operations module
   - Update CLI if needed
   - Add tests

3. **New GUI Component**:
   - Add widget in appropriate `gui/` module
   - Update window structure in `gui/window.rs`
   - Connect signals and events appropriately

## Code Style

- Follow Rust standard formatting: `cargo fmt`
- Run clippy: `cargo clippy`
- Write documentation for public APIs
- Add unit tests for new functionality

## Testing

### Unit Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dn_parsing() {
        let dn = DistinguishedName::new("CN=User,DC=example,DC=com");
        assert_eq!(dn.as_str(), "CN=User,DC=example,DC=com");
    }
}
```

### Integration Tests

Integration tests should be placed in `tests/` directory and require a test LDAP server.

## Debugging

### LDAP Protocol Debugging

Enable LDAP trace logging:
```bash
RUST_LOG=ldap3=trace cargo run
```

### Connection Issues

Check TLS/STARTTLS settings:
```rust
let settings = LdapConnSettings::new()
    .set_starttls(true)
    .set_conn_timeout(Duration::from_secs(10));
```

## Performance Considerations

- Use connection pooling for multiple operations
- Batch modifications when possible
- Limit search result sizes with `size_limit`
- Use specific attribute lists in searches

## Security Best Practices

- Never log passwords or sensitive data
- Always use TLS/STARTTLS for production
- Validate user input before LDAP operations
- Use parameterized queries to prevent injection

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests
5. Run `cargo fmt` and `cargo clippy`
6. Submit a pull request

## Common Issues

### OpenSSL Linking Errors

```bash
export PKG_CONFIG_PATH="/usr/local/opt/openssl/lib/pkgconfig"
```

### LDAP Connection Timeout

- Check firewall rules
- Verify server hostname resolution
- Test with `ldapsearch` command-line tool

### Certificate Verification Failures

Disable verification for testing only:
```rust
server_config.verify_cert = false;
```
