use crate::ldap::LdapConnection;
use anyhow::{Context, Result};
use ldap3::Mod;
use std::collections::HashSet;

pub struct ComputerOperations<'a> {
    connection: &'a mut LdapConnection,
}

impl<'a> ComputerOperations<'a> {
    pub fn new(connection: &'a mut LdapConnection) -> Self {
        Self { connection }
    }

    pub fn create_computer(&mut self, parent_dn: &str, cn: &str, sam_account_name: &str) -> Result<String> {
        let computer_dn = format!("CN={},{}", cn, parent_dn);
        
        let sam = if sam_account_name.ends_with('$') {
            sam_account_name.to_string()
        } else {
            format!("{}$", sam_account_name)
        };

        let mut attrs: Vec<(&str, HashSet<&str>)> = Vec::new();
        
        let mut oc_values = HashSet::new();
        oc_values.insert("top");
        oc_values.insert("person");
        oc_values.insert("organizationalPerson");
        oc_values.insert("user");
        oc_values.insert("computer");
        attrs.push(("objectClass", oc_values));
        
        let mut cn_values = HashSet::new();
        cn_values.insert(cn);
        attrs.push(("cn", cn_values));
        
        let mut sam_values = HashSet::new();
        sam_values.insert(sam.as_str());
        attrs.push(("sAMAccountName", sam_values));
        
        let mut uac_values = HashSet::new();
        uac_values.insert("4096"); // WORKSTATION_TRUST_ACCOUNT
        attrs.push(("userAccountControl", uac_values));

        self.connection.get_conn()
            .add(&computer_dn, attrs)
            .context("Failed to create computer")?
            .success()
            .context("Computer creation failed")?;

        Ok(computer_dn)
    }

    pub fn delete_computer(&mut self, dn: &str) -> Result<()> {
        self.connection.get_conn()
            .delete(dn)
            .context("Failed to delete computer")?
            .success()
            .context("Computer deletion failed")?;
        Ok(())
    }

    pub fn modify_computer(&mut self, dn: &str, modifications: Vec<Mod<&str>>) -> Result<()> {
        self.connection.get_conn()
            .modify(dn, modifications)
            .context("Failed to modify computer")?
            .success()
            .context("Computer modification failed")?;
        Ok(())
    }

    pub fn enable_computer(&mut self, dn: &str) -> Result<()> {
        let mut values = HashSet::new();
        values.insert("4096");
        let mods = vec![
            Mod::Replace("userAccountControl", values),
        ];
        self.modify_computer(dn, mods)
    }

    pub fn disable_computer(&mut self, dn: &str) -> Result<()> {
        let mut values = HashSet::new();
        values.insert("4098");
        let mods = vec![
            Mod::Replace("userAccountControl", values),
        ];
        self.modify_computer(dn, mods)
    }

    pub fn reset_computer(&mut self, dn: &str) -> Result<()> {
        // Reset the computer account (clears password and forces rejoin)
        let mut values = HashSet::new();
        values.insert("4096");
        let mods = vec![
            Mod::Replace("userAccountControl", values),
        ];
        self.modify_computer(dn, mods)
    }

    pub fn update_description(&mut self, dn: &str, description: &str) -> Result<()> {
        let mut values = HashSet::new();
        values.insert(description);
        let mods = vec![
            Mod::Replace("description", values),
        ];
        self.modify_computer(dn, mods)
    }

    pub fn update_location(&mut self, dn: &str, location: &str) -> Result<()> {
        let mut values = HashSet::new();
        values.insert(location);
        let mods = vec![
            Mod::Replace("location", values),
        ];
        self.modify_computer(dn, mods)
    }
}
