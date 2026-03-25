use crate::ldap::LdapConnection;
use crate::models::{User, DistinguishedName};
use anyhow::{Context, Result};
use ldap3::Mod;
use std::collections::HashSet;

pub struct UserOperations<'a> {
    connection: &'a mut LdapConnection,
}

impl<'a> UserOperations<'a> {
    pub fn new(connection: &'a mut LdapConnection) -> Self {
        Self { connection }
    }

    pub fn create_user(&mut self, parent_dn: &str, cn: &str, sam_account_name: &str) -> Result<String> {
        let user_dn = format!("CN={},{}", cn, parent_dn);
        let upn = format!("{}@{}", sam_account_name, self.extract_domain());
        
        let mut attrs: Vec<(&str, HashSet<&str>)> = Vec::new();
        
        let mut oc_values = HashSet::new();
        oc_values.insert("top");
        oc_values.insert("person");
        oc_values.insert("organizationalPerson");
        oc_values.insert("user");
        attrs.push(("objectClass", oc_values));
        
        let mut cn_values = HashSet::new();
        cn_values.insert(cn);
        attrs.push(("cn", cn_values));
        
        let mut sam_values = HashSet::new();
        sam_values.insert(sam_account_name);
        attrs.push(("sAMAccountName", sam_values));

        if self.connection.is_active_directory() {
            let mut upn_values = HashSet::new();
            upn_values.insert(upn.as_str());
            attrs.push(("userPrincipalName", upn_values));
        }

        self.connection.get_conn()
            .add(&user_dn, attrs)
            .context("Failed to create user")?
            .success()
            .context("User creation failed")?;

        Ok(user_dn)
    }

    pub fn delete_user(&mut self, dn: &str) -> Result<()> {
        self.connection.get_conn()
            .delete(dn)
            .context("Failed to delete user")?
            .success()
            .context("User deletion failed")?;
        Ok(())
    }

    pub fn modify_user(&mut self, dn: &str, modifications: Vec<Mod<&str>>) -> Result<()> {
        self.connection.get_conn()
            .modify(dn, modifications)
            .context("Failed to modify user")?
            .success()
            .context("User modification failed")?;
        Ok(())
    }

    pub fn enable_user(&mut self, dn: &str) -> Result<()> {
        // This is AD-specific - modify userAccountControl
        let mut values = HashSet::new();
        values.insert("512");
        let mods = vec![
            Mod::Replace("userAccountControl", values),
        ];
        self.modify_user(dn, mods)
    }

    pub fn disable_user(&mut self, dn: &str) -> Result<()> {
        // This is AD-specific - modify userAccountControl
        let mut values = HashSet::new();
        values.insert("514");
        let mods = vec![
            Mod::Replace("userAccountControl", values),
        ];
        self.modify_user(dn, mods)
    }

    pub fn unlock_user(&mut self, dn: &str) -> Result<()> {
        // This is AD-specific - clear lockoutTime
        let mut values = HashSet::new();
        values.insert("0");
        let mods = vec![
            Mod::Replace("lockoutTime", values),
        ];
        self.modify_user(dn, mods)
    }

    pub fn update_email(&mut self, dn: &str, email: &str) -> Result<()> {
        let mut values = HashSet::new();
        values.insert(email);
        let mods = vec![
            Mod::Replace("mail", values),
        ];
        self.modify_user(dn, mods)
    }

    pub fn update_phone(&mut self, dn: &str, phone: &str) -> Result<()> {
        let mut values = HashSet::new();
        values.insert(phone);
        let mods = vec![
            Mod::Replace("telephoneNumber", values),
        ];
        self.modify_user(dn, mods)
    }

    pub fn add_to_group(&mut self, user_dn: &str, group_dn: &str) -> Result<()> {
        let mut values = HashSet::new();
        values.insert(user_dn);
        let mods = vec![
            Mod::Add("member", values),
        ];
        self.connection.get_conn()
            .modify(group_dn, mods)
            .context("Failed to add user to group")?
            .success()
            .context("Adding user to group failed")?;
        Ok(())
    }

    pub fn remove_from_group(&mut self, user_dn: &str, group_dn: &str) -> Result<()> {
        let mut values = HashSet::new();
        values.insert(user_dn);
        let mods = vec![
            Mod::Delete("member", values),
        ];
        self.connection.get_conn()
            .modify(group_dn, mods)
            .context("Failed to remove user from group")?
            .success()
            .context("Removing user from group failed")?;
        Ok(())
    }

    fn extract_domain(&self) -> String {
        let base_dn = self.connection.get_base_dn();
        base_dn
            .split(',')
            .filter_map(|part| {
                let part = part.trim();
                if part.to_lowercase().starts_with("dc=") {
                    Some(&part[3..])
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
            .join(".")
    }
}
