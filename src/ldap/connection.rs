use crate::config::ServerConfig;
use anyhow::{Context, Result};
use ldap3::{LdapConn, LdapConnSettings};
use std::time::Duration;

pub struct LdapConnection {
    conn: LdapConn,
    server_config: ServerConfig,
}

impl LdapConnection {
    pub async fn connect(server_config: ServerConfig, username: &str, password: &str) -> Result<Self> {
        let url = server_config.get_url();
        
        let settings = LdapConnSettings::new()
            .set_conn_timeout(Duration::from_secs(10))
            .set_starttls(server_config.use_starttls);

        let mut conn = LdapConn::with_settings(settings, &url)
            .context("Failed to connect to LDAP server")?;

        let bind_dn = if let Some(ref dn) = server_config.bind_dn {
            dn.clone()
        } else {
            // For AD, construct user@domain
            if server_config.server_type == crate::config::ServerType::ActiveDirectory {
                format!("{}@{}", username, extract_domain(&server_config.base_dn))
            } else {
                username.to_string()
            }
        };

        conn.simple_bind(&bind_dn, password)
            .context("Failed to authenticate")?
            .success()
            .context("Authentication failed")?;

        Ok(Self {
            conn,
            server_config,
        })
    }

    /// Synchronous connection for GUI (no tokio runtime needed)
    pub fn connect_sync(server_config: ServerConfig, username: &str, password: &str) -> Result<Self> {
        let url = server_config.get_url();
        
        let settings = LdapConnSettings::new()
            .set_conn_timeout(Duration::from_secs(10))
            .set_starttls(server_config.use_starttls);

        let mut conn = LdapConn::with_settings(settings, &url)
            .context("Failed to connect to LDAP server")?;

        let bind_dn = if let Some(ref dn) = server_config.bind_dn {
            dn.clone()
        } else {
            // For AD, construct user@domain
            if server_config.server_type == crate::config::ServerType::ActiveDirectory {
                format!("{}@{}", username, extract_domain(&server_config.base_dn))
            } else {
                username.to_string()
            }
        };

        conn.simple_bind(&bind_dn, password)
            .context("Failed to authenticate")?
            .success()
            .context("Authentication failed")?;

        Ok(Self {
            conn,
            server_config,
        })
    }
    
    /// Test different connection configurations to find what works
    pub fn test_connection(host: &str, username: &str, password: &str, base_dn: &str) -> Vec<(String, Result<()>)> {
        let mut results = Vec::new();
        
        // Test configurations
        let configs = vec![
            ("LDAP (389, no TLS)", 389, false, false),
            ("LDAP with STARTTLS (389)", 389, false, true),
            ("LDAPS (636, TLS)", 636, true, false),
            ("LDAP (389, TLS)", 389, true, false),
        ];
        
        for (desc, port, use_tls, use_starttls) in configs {
            let url = if use_tls {
                format!("ldaps://{}:{}", host, port)
            } else {
                format!("ldap://{}:{}", host, port)
            };
            
            let settings = LdapConnSettings::new()
                .set_conn_timeout(Duration::from_secs(5))
                .set_starttls(use_starttls);
            
            let result = (|| -> Result<()> {
                let mut conn = LdapConn::with_settings(settings, &url)
                    .context("Connection failed")?;
                
                // Try to bind
                let bind_dn = if username.contains('@') {
                    username.to_string()
                } else {
                    format!("{}@{}", username, extract_domain(base_dn))
                };
                
                conn.simple_bind(&bind_dn, password)
                    .context("Bind failed")?
                    .success()
                    .context("Authentication failed")?;
                
                Ok(())
            })();
            
            results.push((desc.to_string(), result));
        }
        
        results
    }

    pub fn get_conn(&mut self) -> &mut LdapConn {
        &mut self.conn
    }

    pub fn get_base_dn(&self) -> &str {
        &self.server_config.base_dn
    }

    pub fn is_active_directory(&self) -> bool {
        self.server_config.server_type == crate::config::ServerType::ActiveDirectory
    }

    /// Search for all OUs
    pub fn search_ous(&mut self) -> Result<Vec<crate::models::OrganizationalUnit>> {
        use ldap3::Scope;
        use ldap3::SearchEntry;
        
        let base_dn = self.server_config.base_dn.clone();
        let filter = "(objectClass=organizationalUnit)";
        
        let result = self.conn
            .search(&base_dn, Scope::Subtree, filter, vec!["*"])
            .context("Failed to search OUs")?;
        
        let (entries, _res) = result.success().context("OU search failed")?;
        
        let ous: Vec<crate::models::OrganizationalUnit> = entries
            .into_iter()
            .map(|entry| {
                let se = SearchEntry::construct(entry);
                let dn = crate::models::DistinguishedName::new(se.dn.clone());
                
                // Store all raw attributes
                let mut raw_attributes = std::collections::HashMap::new();
                for (key, values) in &se.attrs {
                    raw_attributes.insert(key.clone(), values.clone());
                }
                
                let ou = se.attrs.get("ou")
                    .and_then(|v| v.first())
                    .map(|s| s.clone())
                    .unwrap_or_else(|| "Unknown".to_string());
                
                let description = se.attrs.get("description")
                    .and_then(|v| v.first())
                    .map(|s| s.clone());
                
                let managed_by = se.attrs.get("managedBy")
                    .and_then(|v| v.first())
                    .map(|s| crate::models::DistinguishedName::new(s.clone()));
                
                let street = se.attrs.get("street")
                    .and_then(|v| v.first())
                    .map(|s| s.clone());
                
                let city = se.attrs.get("l")
                    .and_then(|v| v.first())
                    .map(|s| s.clone());
                
                let state = se.attrs.get("st")
                    .and_then(|v| v.first())
                    .map(|s| s.clone());
                
                let postal_code = se.attrs.get("postalCode")
                    .and_then(|v| v.first())
                    .map(|s| s.clone());
                
                let country = se.attrs.get("c")
                    .and_then(|v| v.first())
                    .map(|s| s.clone());
                
                let created = se.attrs.get("whenCreated")
                    .and_then(|v| v.first())
                    .map(|s| s.clone());
                
                let modified = se.attrs.get("whenChanged")
                    .and_then(|v| v.first())
                    .map(|s| s.clone());
                
                crate::models::OrganizationalUnit {
                    dn,
                    ou,
                    description,
                    managed_by,
                    street,
                    city,
                    state,
                    postal_code,
                    country,
                    created,
                    modified,
                    raw_attributes,
                }
            })
            .collect();
        
        Ok(ous)
    }
    
    /// Search for objects within a specific DN (OneLevel scope)
    pub fn search_objects_in_container(&mut self, base_dn: &str) -> Result<Vec<crate::models::DirectoryObject>> {
        use ldap3::Scope;
        use ldap3::SearchEntry;
        
        let filter = "(|(objectClass=user)(objectClass=group)(objectClass=computer)(objectClass=organizationalUnit))";
        
        // Get all attributes
        let attrs = vec!["*"];
        
        let result = self.conn
            .search(base_dn, Scope::OneLevel, filter, attrs)
            .context("Failed to search objects")?;
        
        let (entries, _res) = result.success().context("Object search failed")?;
        
        let objects: Vec<crate::models::DirectoryObject> = entries
            .into_iter()
            .filter_map(|entry| {
                let se = SearchEntry::construct(entry);
                
                // Store all raw attributes
                let mut raw_attrs = std::collections::HashMap::new();
                for (key, values) in &se.attrs {
                    raw_attrs.insert(key.clone(), values.clone());
                }
                
                let object_classes: Vec<String> = se.attrs.get("objectClass")
                    .map(|v| v.iter().map(|s| s.to_lowercase()).collect())
                    .unwrap_or_default();
                
                let dn = crate::models::DistinguishedName::new(se.dn.clone());
                
                // Determine object type and create appropriate object
                if object_classes.contains(&"organizationalunit".to_string()) {
                    let ou = se.attrs.get("ou")
                        .and_then(|v| v.first())
                        .map(|s| s.clone())
                        .unwrap_or_else(|| "Unknown".to_string());
                    
                    let description = se.attrs.get("description")
                        .and_then(|v| v.first())
                        .map(|s| s.clone());
                    
                    let created = se.attrs.get("whenCreated")
                        .and_then(|v| v.first())
                        .map(|s| format_ad_date(s));
                    
                    let modified = se.attrs.get("whenChanged")
                        .and_then(|v| v.first())
                        .map(|s| format_ad_date(s));
                    
                    Some(crate::models::DirectoryObject::OrganizationalUnit(
                        crate::models::OrganizationalUnit {
                            dn,
                            ou,
                            description,
                            managed_by: None,
                            street: None,
                            city: None,
                            state: None,
                            postal_code: None,
                            country: None,
                            created,
                            modified,
                            raw_attributes: raw_attrs,
                        }
                    ))
                } else if object_classes.contains(&"user".to_string()) && !object_classes.contains(&"computer".to_string()) {
                    let cn = se.attrs.get("cn")
                        .and_then(|v| v.first())
                        .map(|s| s.clone())
                        .unwrap_or_else(|| "Unknown".to_string());
                    
                    let sam_account_name = se.attrs.get("sAMAccountName")
                        .and_then(|v| v.first())
                        .map(|s| s.clone());
                    
                    let mail = se.attrs.get("mail")
                        .and_then(|v| v.first())
                        .map(|s| s.clone());
                    
                    let created = se.attrs.get("whenCreated")
                        .and_then(|v| v.first())
                        .map(|s| format_ad_date(s));
                    
                    let modified = se.attrs.get("whenChanged")
                        .and_then(|v| v.first())
                        .map(|s| format_ad_date(s));
                    
                    // Parse userAccountControl to check if account is enabled
                    let enabled = se.attrs.get("userAccountControl")
                        .and_then(|v| v.first())
                        .and_then(|s| s.parse::<u32>().ok())
                        .map(|uac| (uac & 0x02) == 0) // ACCOUNTDISABLE flag
                        .unwrap_or(true);
                    
                    Some(crate::models::DirectoryObject::User(
                        crate::models::User {
                            dn,
                            cn,
                            sam_account_name,
                            email: mail,
                            given_name: None,
                            surname: None,
                            display_name: None,
                            user_principal_name: None,
                            description: None,
                            enabled,
                            password_never_expires: false,
                            must_change_password: false,
                            cannot_change_password: false,
                            account_locked: false,
                            member_of: vec![],
                            home_directory: None,
                            home_drive: None,
                            profile_path: None,
                            script_path: None,
                            telephone_number: None,
                            mobile: None,
                            created,
                            modified,
                            raw_attributes: raw_attrs,
                        }
                    ))
                } else if object_classes.contains(&"group".to_string()) {
                    let cn = se.attrs.get("cn")
                        .and_then(|v| v.first())
                        .map(|s| s.clone())
                        .unwrap_or_else(|| "Unknown".to_string());
                    
                    let sam_account_name = se.attrs.get("sAMAccountName")
                        .and_then(|v| v.first())
                        .map(|s| s.clone());
                    
                    let description = se.attrs.get("description")
                        .and_then(|v| v.first())
                        .map(|s| s.clone());
                    
                    let created = se.attrs.get("whenCreated")
                        .and_then(|v| v.first())
                        .map(|s| format_ad_date(s));
                    
                    let modified = se.attrs.get("whenChanged")
                        .and_then(|v| v.first())
                        .map(|s| format_ad_date(s));
                    
                    Some(crate::models::DirectoryObject::Group(
                        crate::models::Group {
                            dn,
                            cn,
                            sam_account_name,
                            description,
                            group_scope: crate::models::group::GroupScope::Global,
                            group_type: crate::models::group::GroupType::Security,
                            members: vec![],
                            member_of: vec![],
                            email: None,
                            created,
                            modified,
                            raw_attributes: raw_attrs,
                        }
                    ))
                } else if object_classes.contains(&"computer".to_string()) {
                    let cn = se.attrs.get("cn")
                        .and_then(|v| v.first())
                        .map(|s| s.clone())
                        .unwrap_or_else(|| "Unknown".to_string());
                    
                    let sam_account_name = se.attrs.get("sAMAccountName")
                        .and_then(|v| v.first())
                        .map(|s| s.clone());
                    
                    let operating_system = se.attrs.get("operatingSystem")
                        .and_then(|v| v.first())
                        .map(|s| s.clone());
                    
                    let created = se.attrs.get("whenCreated")
                        .and_then(|v| v.first())
                        .map(|s| format_ad_date(s));
                    
                    let modified = se.attrs.get("whenChanged")
                        .and_then(|v| v.first())
                        .map(|s| format_ad_date(s));
                    
                    // Parse userAccountControl to check if account is enabled
                    let enabled = se.attrs.get("userAccountControl")
                        .and_then(|v| v.first())
                        .and_then(|s| s.parse::<u32>().ok())
                        .map(|uac| (uac & 0x02) == 0) // ACCOUNTDISABLE flag
                        .unwrap_or(true);
                    
                    Some(crate::models::DirectoryObject::Computer(
                        crate::models::Computer {
                            dn,
                            cn,
                            sam_account_name,
                            dns_host_name: None,
                            operating_system,
                            operating_system_version: None,
                            description: None,
                            enabled,
                            member_of: vec![],
                            service_principal_names: vec![],
                            location: None,
                            managed_by: None,
                            created,
                            modified,
                            last_logon: None,
                            raw_attributes: raw_attrs,
                        }
                    ))
                } else {
                    None
                }
            })
            .collect();
        
        Ok(objects)
    }
}

fn extract_domain(base_dn: &str) -> String {
    base_dn
        .split(',')
        .filter_map(|part| {
            let part = part.trim();
            if part.to_uppercase().starts_with("DC=") {
                Some(part[3..].to_string())
            } else {
                None
            }
        })
        .collect::<Vec<_>>()
        .join(".")
}

/// Format Active Directory date (LDAP GeneralizedTime) to a readable format
fn format_ad_date(ad_date: &str) -> String {
    // AD dates are in format: 20231110193045.0Z
    // Convert to: 2023-11-10 19:30:45
    if ad_date.len() >= 14 {
        let year = &ad_date[0..4];
        let month = &ad_date[4..6];
        let day = &ad_date[6..8];
        let hour = &ad_date[8..10];
        let minute = &ad_date[10..12];
        let second = &ad_date[12..14];
        format!("{}-{}-{} {}:{}:{}", year, month, day, hour, minute, second)
    } else {
        ad_date.to_string()
    }
}
