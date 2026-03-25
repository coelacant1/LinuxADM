use crate::ldap::LdapConnection;
use crate::models::DistinguishedName;
use anyhow::{Context, Result};
use ldap3::Mod;
use std::collections::HashSet;

pub struct GroupOperations<'a> {
    connection: &'a mut LdapConnection,
}

impl<'a> GroupOperations<'a> {
    pub fn new(connection: &'a mut LdapConnection) -> Self {
        Self { connection }
    }

    pub fn create_group(&mut self, parent_dn: &str, cn: &str, sam_account_name: &str, is_security: bool) -> Result<String> {
        let group_dn = format!("CN={},{}", cn, parent_dn);
        
        let group_type = if is_security {
            "-2147483646" // Global security group
        } else {
            "2" // Global distribution group
        };

        let mut attrs: Vec<(&str, HashSet<&str>)> = Vec::new();
        
        let mut oc_values = HashSet::new();
        oc_values.insert("top");
        oc_values.insert("group");
        attrs.push(("objectClass", oc_values));
        
        let mut cn_values = HashSet::new();
        cn_values.insert(cn);
        attrs.push(("cn", cn_values));
        
        let mut sam_values = HashSet::new();
        sam_values.insert(sam_account_name);
        attrs.push(("sAMAccountName", sam_values));
        
        let mut gt_values = HashSet::new();
        gt_values.insert(group_type);
        attrs.push(("groupType", gt_values));

        self.connection.get_conn()
            .add(&group_dn, attrs)
            .context("Failed to create group")?
            .success()
            .context("Group creation failed")?;

        Ok(group_dn)
    }

    pub fn delete_group(&mut self, dn: &str) -> Result<()> {
        self.connection.get_conn()
            .delete(dn)
            .context("Failed to delete group")?
            .success()
            .context("Group deletion failed")?;
        Ok(())
    }

    pub fn modify_group(&mut self, dn: &str, modifications: Vec<Mod<&str>>) -> Result<()> {
        self.connection.get_conn()
            .modify(dn, modifications)
            .context("Failed to modify group")?
            .success()
            .context("Group modification failed")?;
        Ok(())
    }

    pub fn add_member(&mut self, group_dn: &str, member_dn: &str) -> Result<()> {
        let mut values = HashSet::new();
        values.insert(member_dn);
        let mods = vec![
            Mod::Add("member", values),
        ];
        self.modify_group(group_dn, mods)
    }

    pub fn remove_member(&mut self, group_dn: &str, member_dn: &str) -> Result<()> {
        let mut values = HashSet::new();
        values.insert(member_dn);
        let mods = vec![
            Mod::Delete("member", values),
        ];
        self.modify_group(group_dn, mods)
    }

    pub fn update_description(&mut self, dn: &str, description: &str) -> Result<()> {
        let mut values = HashSet::new();
        values.insert(description);
        let mods = vec![
            Mod::Replace("description", values),
        ];
        self.modify_group(dn, mods)
    }

    pub fn update_email(&mut self, dn: &str, email: &str) -> Result<()> {
        let mut values = HashSet::new();
        values.insert(email);
        let mods = vec![
            Mod::Replace("mail", values),
        ];
        self.modify_group(dn, mods)
    }
}
