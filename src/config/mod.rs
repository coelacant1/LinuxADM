use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ServerType {
    ActiveDirectory,
    GenericLDAP,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub name: String,
    pub server_type: ServerType,
    pub host: String,
    pub port: u16,
    pub use_tls: bool,
    pub use_starttls: bool,
    pub base_dn: String,
    pub bind_dn: Option<String>,
    pub verify_cert: bool,
}

impl ServerConfig {
    pub fn new_ad(name: String, host: String, base_dn: String) -> Self {
        Self {
            name,
            server_type: ServerType::ActiveDirectory,
            host,
            port: 389,
            use_tls: false,
            use_starttls: true,
            base_dn,
            bind_dn: None,
            verify_cert: true,
        }
    }

    pub fn new_ldap(name: String, host: String, port: u16, base_dn: String) -> Self {
        Self {
            name,
            server_type: ServerType::GenericLDAP,
            host,
            port,
            use_tls: false,
            use_starttls: false,
            base_dn,
            bind_dn: None,
            verify_cert: true,
        }
    }

    pub fn get_url(&self) -> String {
        let scheme = if self.use_tls { "ldaps" } else { "ldap" };
        format!("{}://{}:{}", scheme, self.host, self.port)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub servers: Vec<ServerConfig>,
    pub default_server: Option<String>,
    pub log_level: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            servers: Vec::new(),
            default_server: None,
            log_level: "info".to_string(),
        }
    }
}

impl AppConfig {
    pub fn load(path: &PathBuf) -> anyhow::Result<Self> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let contents = std::fs::read_to_string(path)?;
        let config: AppConfig = toml::from_str(&contents)?;
        Ok(config)
    }

    pub fn save(&self, path: &PathBuf) -> anyhow::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let contents = toml::to_string_pretty(self)?;
        std::fs::write(path, contents)?;
        Ok(())
    }

    pub fn add_server(&mut self, server: ServerConfig) {
        self.servers.push(server);
    }

    pub fn remove_server(&mut self, name: &str) -> bool {
        if let Some(pos) = self.servers.iter().position(|s| s.name == name) {
            self.servers.remove(pos);
            if self.default_server.as_deref() == Some(name) {
                self.default_server = None;
            }
            true
        } else {
            false
        }
    }

    pub fn get_server(&self, name: &str) -> Option<&ServerConfig> {
        self.servers.iter().find(|s| s.name == name)
    }
}
