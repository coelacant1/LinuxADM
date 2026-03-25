use serde::{Deserialize, Serialize};
use super::DistinguishedName;
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrganizationalUnit {
    pub dn: DistinguishedName,
    pub ou: String,
    pub description: Option<String>,
    pub managed_by: Option<DistinguishedName>,
    pub street: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
    pub created: Option<String>,
    pub modified: Option<String>,
    #[serde(default)]
    pub raw_attributes: HashMap<String, Vec<String>>,
}

impl OrganizationalUnit {
    pub fn new(dn: DistinguishedName, ou: String) -> Self {
        Self {
            dn,
            ou,
            description: None,
            managed_by: None,
            street: None,
            city: None,
            state: None,
            postal_code: None,
            country: None,
            created: None,
            modified: None,
            raw_attributes: HashMap::new(),
        }
    }
}
