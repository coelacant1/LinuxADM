use serde::{Deserialize, Serialize};
use super::DistinguishedName;
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub dn: DistinguishedName,
    pub cn: String,
    pub sam_account_name: Option<String>,
    pub user_principal_name: Option<String>,
    pub display_name: Option<String>,
    pub given_name: Option<String>,
    pub surname: Option<String>,
    pub email: Option<String>,
    pub description: Option<String>,
    pub enabled: bool,
    pub password_never_expires: bool,
    pub must_change_password: bool,
    pub cannot_change_password: bool,
    pub account_locked: bool,
    pub member_of: Vec<DistinguishedName>,
    pub home_directory: Option<String>,
    pub home_drive: Option<String>,
    pub profile_path: Option<String>,
    pub script_path: Option<String>,
    pub telephone_number: Option<String>,
    pub mobile: Option<String>,
    pub created: Option<String>,
    pub modified: Option<String>,
    #[serde(default)]
    pub raw_attributes: HashMap<String, Vec<String>>,
}

impl User {
    pub fn new(dn: DistinguishedName, cn: String) -> Self {
        Self {
            dn,
            cn,
            sam_account_name: None,
            user_principal_name: None,
            display_name: None,
            given_name: None,
            surname: None,
            email: None,
            description: None,
            enabled: true,
            password_never_expires: false,
            must_change_password: false,
            cannot_change_password: false,
            account_locked: false,
            member_of: Vec::new(),
            home_directory: None,
            home_drive: None,
            profile_path: None,
            script_path: None,
            telephone_number: None,
            mobile: None,
            created: None,
            modified: None,
            raw_attributes: HashMap::new(),
        }
    }
}
