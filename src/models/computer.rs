use serde::{Deserialize, Serialize};
use super::DistinguishedName;
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Computer {
    pub dn: DistinguishedName,
    pub cn: String,
    pub sam_account_name: Option<String>,
    pub dns_host_name: Option<String>,
    pub operating_system: Option<String>,
    pub operating_system_version: Option<String>,
    pub description: Option<String>,
    pub enabled: bool,
    pub member_of: Vec<DistinguishedName>,
    pub service_principal_names: Vec<String>,
    pub location: Option<String>,
    pub managed_by: Option<DistinguishedName>,
    pub created: Option<String>,
    pub modified: Option<String>,
    pub last_logon: Option<String>,
    #[serde(default)]
    pub raw_attributes: HashMap<String, Vec<String>>,
}

impl Computer {
    pub fn new(dn: DistinguishedName, cn: String) -> Self {
        Self {
            dn,
            cn,
            sam_account_name: None,
            dns_host_name: None,
            operating_system: None,
            operating_system_version: None,
            description: None,
            enabled: true,
            member_of: Vec::new(),
            service_principal_names: Vec::new(),
            location: None,
            managed_by: None,
            created: None,
            modified: None,
            last_logon: None,
            raw_attributes: HashMap::new(),
        }
    }
}
