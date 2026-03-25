// Search utilities for LDAP queries
use ldap3::Scope;

pub struct SearchOptions {
    pub base_dn: String,
    pub scope: Scope,
    pub filter: String,
    pub attributes: Vec<String>,
    pub size_limit: i32,
}

impl SearchOptions {
    pub fn new(base_dn: String, filter: String) -> Self {
        Self {
            base_dn,
            scope: Scope::Subtree,
            filter,
            attributes: vec!["*".to_string()],
            size_limit: 0,
        }
    }

    pub fn with_scope(mut self, scope: Scope) -> Self {
        self.scope = scope;
        self
    }

    pub fn with_attributes(mut self, attrs: Vec<String>) -> Self {
        self.attributes = attrs;
        self
    }

    pub fn with_size_limit(mut self, limit: i32) -> Self {
        self.size_limit = limit;
        self
    }
}

pub fn build_user_filter(sam_account_name: Option<&str>) -> String {
    if let Some(sam) = sam_account_name {
        format!("(&(objectClass=user)(sAMAccountName={}))", sam)
    } else {
        "(objectClass=user)".to_string()
    }
}

pub fn build_group_filter(sam_account_name: Option<&str>) -> String {
    if let Some(sam) = sam_account_name {
        format!("(&(objectClass=group)(sAMAccountName={}))", sam)
    } else {
        "(objectClass=group)".to_string()
    }
}

pub fn build_computer_filter(name: Option<&str>) -> String {
    if let Some(n) = name {
        format!("(&(objectClass=computer)(cn={}))", n)
    } else {
        "(objectClass=computer)".to_string()
    }
}
