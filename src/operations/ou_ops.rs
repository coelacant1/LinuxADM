use crate::ldap::LdapConnection;
use anyhow::{Context, Result};
use ldap3::Mod;
use std::collections::HashSet;

pub struct OUOperations<'a> {
    connection: &'a mut LdapConnection,
}

impl<'a> OUOperations<'a> {
    pub fn new(connection: &'a mut LdapConnection) -> Self {
        Self { connection }
    }

    pub fn create_ou(&mut self, parent_dn: &str, ou_name: &str) -> Result<String> {
        let ou_dn = format!("OU={},{}", ou_name, parent_dn);
        
        let mut attrs: Vec<(&str, HashSet<&str>)> = Vec::new();
        
        let mut oc_values = HashSet::new();
        oc_values.insert("top");
        oc_values.insert("organizationalUnit");
        attrs.push(("objectClass", oc_values));
        
        let mut ou_values = HashSet::new();
        ou_values.insert(ou_name);
        attrs.push(("ou", ou_values));

        self.connection.get_conn()
            .add(&ou_dn, attrs)
            .context("Failed to create OU")?
            .success()
            .context("OU creation failed")?;

        Ok(ou_dn)
    }

    pub fn delete_ou(&mut self, dn: &str) -> Result<()> {
        self.connection.get_conn()
            .delete(dn)
            .context("Failed to delete OU")?
            .success()
            .context("OU deletion failed")?;
        Ok(())
    }

    pub fn modify_ou(&mut self, dn: &str, modifications: Vec<Mod<&str>>) -> Result<()> {
        self.connection.get_conn()
            .modify(dn, modifications)
            .context("Failed to modify OU")?
            .success()
            .context("OU modification failed")?;
        Ok(())
    }

    pub fn update_description(&mut self, dn: &str, description: &str) -> Result<()> {
        let mut values = HashSet::new();
        values.insert(description);
        let mods = vec![
            Mod::Replace("description", values),
        ];
        self.modify_ou(dn, mods)
    }

    pub fn update_managed_by(&mut self, dn: &str, manager_dn: &str) -> Result<()> {
        let mut values = HashSet::new();
        values.insert(manager_dn);
        let mods = vec![
            Mod::Replace("managedBy", values),
        ];
        self.modify_ou(dn, mods)
    }

    pub fn update_location(&mut self, dn: &str, street: Option<&str>, city: Option<&str>, 
                           state: Option<&str>, postal_code: Option<&str>, country: Option<&str>) -> Result<()> {
        let mut mods = Vec::new();

        if let Some(s) = street {
            let mut values = HashSet::new();
            values.insert(s);
            mods.push(Mod::Replace("street", values));
        }
        if let Some(c) = city {
            let mut values = HashSet::new();
            values.insert(c);
            mods.push(Mod::Replace("l", values));
        }
        if let Some(st) = state {
            let mut values = HashSet::new();
            values.insert(st);
            mods.push(Mod::Replace("st", values));
        }
        if let Some(pc) = postal_code {
            let mut values = HashSet::new();
            values.insert(pc);
            mods.push(Mod::Replace("postalCode", values));
        }
        if let Some(co) = country {
            let mut values = HashSet::new();
            values.insert(co);
            mods.push(Mod::Replace("c", values));
        }

        if !mods.is_empty() {
            self.modify_ou(dn, mods)?;
        }

        Ok(())
    }
}
