use serde::{Deserialize, Serialize};
use super::DistinguishedName;
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum GroupScope {
    DomainLocal,
    Global,
    Universal,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum GroupType {
    Security,
    Distribution,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Group {
    pub dn: DistinguishedName,
    pub cn: String,
    pub sam_account_name: Option<String>,
    pub description: Option<String>,
    pub group_scope: GroupScope,
    pub group_type: GroupType,
    pub members: Vec<DistinguishedName>,
    pub member_of: Vec<DistinguishedName>,
    pub email: Option<String>,
    pub created: Option<String>,
    pub modified: Option<String>,
    #[serde(default)]
    pub raw_attributes: HashMap<String, Vec<String>>,
}

impl Group {
    pub fn new(dn: DistinguishedName, cn: String) -> Self {
        Self {
            dn,
            cn,
            sam_account_name: None,
            description: None,
            group_scope: GroupScope::Global,
            group_type: GroupType::Security,
            members: Vec::new(),
            member_of: Vec::new(),
            email: None,
            created: None,
            modified: None,
            raw_attributes: HashMap::new(),
        }
    }
}
