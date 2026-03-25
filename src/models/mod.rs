pub mod user;
pub mod group;
pub mod computer;
pub mod organizational_unit;

pub use user::User;
pub use group::Group;
pub use computer::Computer;
pub use organizational_unit::OrganizationalUnit;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DirectoryObject {
    User(User),
    Group(Group),
    Computer(Computer),
    OrganizationalUnit(OrganizationalUnit),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DistinguishedName(pub String);

impl DistinguishedName {
    pub fn new(dn: impl Into<String>) -> Self {
        Self(dn.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
