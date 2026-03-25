use super::connection::LdapConnection;
use crate::models::{*, group::{GroupType, GroupScope}};
use anyhow::{Context, Result};
use ldap3::{Scope, SearchEntry};

pub struct LdapClient {
    connection: LdapConnection,
}

impl LdapClient {
    pub fn new(connection: LdapConnection) -> Self {
        Self { connection }
    }

    pub async fn search_users(&mut self, base_dn: Option<&str>) -> Result<Vec<User>> {
        let base = base_dn.unwrap_or_else(|| self.connection.get_base_dn()).to_string();
        let filter = "(objectClass=user)";
        let attrs = vec!["*"];  // Get all attributes

        let result = self.connection.get_conn()
            .search(&base, Scope::Subtree, filter, attrs)?
            .success()?;

        let mut users = Vec::new();
        for entry in result.0 {
            let search_entry = SearchEntry::construct(entry);
            if let Some(user) = self.parse_user(search_entry)? {
                users.push(user);
            }
        }

        Ok(users)
    }

    pub async fn search_groups(&mut self, base_dn: Option<&str>) -> Result<Vec<Group>> {
        let base = base_dn.unwrap_or_else(|| self.connection.get_base_dn()).to_string();
        let filter = "(objectClass=group)";
        let attrs = vec!["*"];  // Get all attributes

        let result = self.connection.get_conn()
            .search(&base, Scope::Subtree, filter, attrs)?
            .success()?;

        let mut groups = Vec::new();
        for entry in result.0 {
            let search_entry = SearchEntry::construct(entry);
            if let Some(group) = self.parse_group(search_entry)? {
                groups.push(group);
            }
        }

        Ok(groups)
    }

    pub async fn search_computers(&mut self, base_dn: Option<&str>) -> Result<Vec<Computer>> {
        let base = base_dn.unwrap_or_else(|| self.connection.get_base_dn()).to_string();
        let filter = "(objectClass=computer)";
        let attrs = vec!["*"];  // Get all attributes

        let result = self.connection.get_conn()
            .search(&base, Scope::Subtree, filter, attrs)?
            .success()?;

        let mut computers = Vec::new();
        for entry in result.0 {
            let search_entry = SearchEntry::construct(entry);
            if let Some(computer) = self.parse_computer(search_entry)? {
                computers.push(computer);
            }
        }

        Ok(computers)
    }

    pub async fn search_ous(&mut self, base_dn: Option<&str>) -> Result<Vec<OrganizationalUnit>> {
        let base = base_dn.unwrap_or_else(|| self.connection.get_base_dn()).to_string();
        let filter = "(objectClass=organizationalUnit)";
        let attrs = vec!["*"];  // Get all attributes

        let result = self.connection.get_conn()
            .search(&base, Scope::Subtree, filter, attrs)?
            .success()?;

        let mut ous = Vec::new();
        for entry in result.0 {
            let search_entry = SearchEntry::construct(entry);
            if let Some(ou) = self.parse_ou(search_entry)? {
                ous.push(ou);
            }
        }

        Ok(ous)
    }

    fn parse_user(&self, entry: SearchEntry) -> Result<Option<User>> {
        let dn = DistinguishedName::new(entry.dn.clone());
        let cn = entry.attrs.get("cn")
            .and_then(|v| v.first())
            .map(|s| s.clone());

        if cn.is_none() {
            return Ok(None);
        }

        let mut user = User::new(dn, cn.unwrap());
        
        // Store all raw attributes
        for (key, values) in &entry.attrs {
            user.raw_attributes.insert(key.clone(), values.clone());
        }
        
        user.sam_account_name = entry.attrs.get("sAMAccountName")
            .and_then(|v| v.first()).cloned();
        user.user_principal_name = entry.attrs.get("userPrincipalName")
            .and_then(|v| v.first()).cloned();
        user.display_name = entry.attrs.get("displayName")
            .and_then(|v| v.first()).cloned();
        user.given_name = entry.attrs.get("givenName")
            .and_then(|v| v.first()).cloned();
        user.surname = entry.attrs.get("sn")
            .and_then(|v| v.first()).cloned();
        user.email = entry.attrs.get("mail")
            .and_then(|v| v.first()).cloned();
        user.description = entry.attrs.get("description")
            .and_then(|v| v.first()).cloned();

        if let Some(member_of) = entry.attrs.get("memberOf") {
            user.member_of = member_of.iter()
                .map(|dn| DistinguishedName::new(dn.clone()))
                .collect();
        }

        user.home_directory = entry.attrs.get("homeDirectory")
            .and_then(|v| v.first()).cloned();
        user.home_drive = entry.attrs.get("homeDrive")
            .and_then(|v| v.first()).cloned();
        user.profile_path = entry.attrs.get("profilePath")
            .and_then(|v| v.first()).cloned();
        user.script_path = entry.attrs.get("scriptPath")
            .and_then(|v| v.first()).cloned();
        user.telephone_number = entry.attrs.get("telephoneNumber")
            .and_then(|v| v.first()).cloned();
        user.mobile = entry.attrs.get("mobile")
            .and_then(|v| v.first()).cloned();

        if let Some(uac) = entry.attrs.get("userAccountControl")
            .and_then(|v| v.first())
            .and_then(|s| s.parse::<u32>().ok()) {
            user.enabled = (uac & 0x02) == 0;
            user.password_never_expires = (uac & 0x10000) != 0;
            user.account_locked = (uac & 0x10) != 0;
        }

        user.created = entry.attrs.get("whenCreated")
            .and_then(|v| v.first()).cloned();
        user.modified = entry.attrs.get("whenChanged")
            .and_then(|v| v.first()).cloned();

        Ok(Some(user))
    }

    fn parse_group(&self, entry: SearchEntry) -> Result<Option<Group>> {
        let dn = DistinguishedName::new(entry.dn.clone());
        let cn = entry.attrs.get("cn")
            .and_then(|v| v.first())
            .map(|s| s.clone());

        if cn.is_none() {
            return Ok(None);
        }

        let mut group = Group::new(dn, cn.unwrap());
        
        // Store all raw attributes
        for (key, values) in &entry.attrs {
            group.raw_attributes.insert(key.clone(), values.clone());
        }
        
        group.sam_account_name = entry.attrs.get("sAMAccountName")
            .and_then(|v| v.first()).cloned();
        group.description = entry.attrs.get("description")
            .and_then(|v| v.first()).cloned();
        group.email = entry.attrs.get("mail")
            .and_then(|v| v.first()).cloned();

        if let Some(members) = entry.attrs.get("member") {
            group.members = members.iter()
                .map(|dn| DistinguishedName::new(dn.clone()))
                .collect();
        }

        if let Some(member_of) = entry.attrs.get("memberOf") {
            group.member_of = member_of.iter()
                .map(|dn| DistinguishedName::new(dn.clone()))
                .collect();
        }

        if let Some(group_type) = entry.attrs.get("groupType")
            .and_then(|v| v.first())
            .and_then(|s| s.parse::<i32>().ok()) {
            
            group.group_type = if (group_type & 0x80000000u32 as i32) != 0 {
                GroupType::Security
            } else {
                GroupType::Distribution
            };

            let scope_flags = group_type & 0x0000000F;
            group.group_scope = match scope_flags {
                2 => GroupScope::Global,
                4 => GroupScope::DomainLocal,
                8 => GroupScope::Universal,
                _ => GroupScope::Global,
            };
        }

        group.created = entry.attrs.get("whenCreated")
            .and_then(|v| v.first()).cloned();
        group.modified = entry.attrs.get("whenChanged")
            .and_then(|v| v.first()).cloned();

        Ok(Some(group))
    }

    fn parse_computer(&self, entry: SearchEntry) -> Result<Option<Computer>> {
        let dn = DistinguishedName::new(entry.dn.clone());
        let cn = entry.attrs.get("cn")
            .and_then(|v| v.first())
            .map(|s| s.clone());

        if cn.is_none() {
            return Ok(None);
        }

        let mut computer = Computer::new(dn, cn.unwrap());
        
        // Store all raw attributes
        for (key, values) in &entry.attrs {
            computer.raw_attributes.insert(key.clone(), values.clone());
        }
        
        computer.sam_account_name = entry.attrs.get("sAMAccountName")
            .and_then(|v| v.first()).cloned();
        computer.dns_host_name = entry.attrs.get("dNSHostName")
            .and_then(|v| v.first()).cloned();
        computer.operating_system = entry.attrs.get("operatingSystem")
            .and_then(|v| v.first()).cloned();
        computer.operating_system_version = entry.attrs.get("operatingSystemVersion")
            .and_then(|v| v.first()).cloned();
        computer.description = entry.attrs.get("description")
            .and_then(|v| v.first()).cloned();
        computer.location = entry.attrs.get("location")
            .and_then(|v| v.first()).cloned();

        if let Some(member_of) = entry.attrs.get("memberOf") {
            computer.member_of = member_of.iter()
                .map(|dn| DistinguishedName::new(dn.clone()))
                .collect();
        }

        if let Some(spns) = entry.attrs.get("servicePrincipalName") {
            computer.service_principal_names = spns.clone();
        }

        computer.managed_by = entry.attrs.get("managedBy")
            .and_then(|v| v.first())
            .map(|dn| DistinguishedName::new(dn.clone()));

        if let Some(uac) = entry.attrs.get("userAccountControl")
            .and_then(|v| v.first())
            .and_then(|s| s.parse::<u32>().ok()) {
            computer.enabled = (uac & 0x02) == 0;
        }

        computer.created = entry.attrs.get("whenCreated")
            .and_then(|v| v.first()).cloned();
        computer.modified = entry.attrs.get("whenChanged")
            .and_then(|v| v.first()).cloned();
        computer.last_logon = entry.attrs.get("lastLogon")
            .and_then(|v| v.first()).cloned();

        Ok(Some(computer))
    }

    fn parse_ou(&self, entry: SearchEntry) -> Result<Option<OrganizationalUnit>> {
        let dn = DistinguishedName::new(entry.dn.clone());
        let ou = entry.attrs.get("ou")
            .and_then(|v| v.first())
            .map(|s| s.clone());

        if ou.is_none() {
            return Ok(None);
        }

        let mut organizational_unit = OrganizationalUnit::new(dn, ou.unwrap());
        
        // Store all raw attributes
        for (key, values) in &entry.attrs {
            organizational_unit.raw_attributes.insert(key.clone(), values.clone());
        }
        
        organizational_unit.description = entry.attrs.get("description")
            .and_then(|v| v.first()).cloned();
        organizational_unit.managed_by = entry.attrs.get("managedBy")
            .and_then(|v| v.first())
            .map(|dn| DistinguishedName::new(dn.clone()));
        organizational_unit.street = entry.attrs.get("street")
            .and_then(|v| v.first()).cloned();
        organizational_unit.city = entry.attrs.get("l")
            .and_then(|v| v.first()).cloned();
        organizational_unit.state = entry.attrs.get("st")
            .and_then(|v| v.first()).cloned();
        organizational_unit.postal_code = entry.attrs.get("postalCode")
            .and_then(|v| v.first()).cloned();
        organizational_unit.country = entry.attrs.get("c")
            .and_then(|v| v.first()).cloned();
        organizational_unit.created = entry.attrs.get("whenCreated")
            .and_then(|v| v.first()).cloned();
        organizational_unit.modified = entry.attrs.get("whenChanged")
            .and_then(|v| v.first()).cloned();

        Ok(Some(organizational_unit))
    }
}
