use crate::ldap::LdapConnection;
use anyhow::{Context, Result};
use std::collections::HashSet;

pub struct PasswordOperations<'a> {
    connection: &'a mut LdapConnection,
}

impl<'a> PasswordOperations<'a> {
    pub fn new(connection: &'a mut LdapConnection) -> Self {
        Self { connection }
    }

    pub fn change_password(&mut self, user_dn: &str, new_password: &str) -> Result<()> {
        if self.connection.is_active_directory() {
            self.change_password_ad(user_dn, new_password)
        } else {
            self.change_password_ldap(user_dn, new_password)
        }
    }

    fn change_password_ad(&mut self, user_dn: &str, new_password: &str) -> Result<()> {
        // Active Directory requires UTF-16LE encoding with quotes
        let quoted_password = format!("\"{}\"", new_password);
        let mut utf16_password: Vec<u8> = Vec::new();
        
        for c in quoted_password.encode_utf16() {
            utf16_password.push((c & 0xFF) as u8);
            utf16_password.push((c >> 8) as u8);
        }

        let password_str = String::from_utf8_lossy(&utf16_password).to_string();
        let mut values = HashSet::new();
        values.insert(password_str.as_str());
        let mods = vec![
            ldap3::Mod::Replace("unicodePwd", values),
        ];

        self.connection.get_conn()
            .modify(user_dn, mods)
            .context("Failed to change password")?
            .success()
            .context("Password change failed")?;

        Ok(())
    }

    fn change_password_ldap(&mut self, user_dn: &str, new_password: &str) -> Result<()> {
        // Generic LDAP password change using userPassword attribute
        let mut values = HashSet::new();
        values.insert(new_password);
        let mods = vec![
            ldap3::Mod::Replace("userPassword", values),
        ];

        self.connection.get_conn()
            .modify(user_dn, mods)
            .context("Failed to change password")?
            .success()
            .context("Password change failed")?;

        Ok(())
    }

    pub fn expire_password(&mut self, user_dn: &str) -> Result<()> {
        // Force user to change password at next logon (AD-specific)
        let mut values = HashSet::new();
        values.insert("0");
        let mods = vec![
            ldap3::Mod::Replace("pwdLastSet", values),
        ];

        self.connection.get_conn()
            .modify(user_dn, mods)
            .context("Failed to expire password")?
            .success()
            .context("Password expiration failed")?;

        Ok(())
    }

    pub fn set_password_never_expires(&mut self, user_dn: &str, never_expires: bool) -> Result<()> {
        // Modify userAccountControl flag (AD-specific)
        let uac_value = if never_expires {
            "66048" // NORMAL_ACCOUNT | DONT_EXPIRE_PASSWORD
        } else {
            "512" // NORMAL_ACCOUNT
        };

        let mut values = HashSet::new();
        values.insert(uac_value);
        let mods = vec![
            ldap3::Mod::Replace("userAccountControl", values),
        ];

        self.connection.get_conn()
            .modify(user_dn, mods)
            .context("Failed to set password expiration policy")?
            .success()
            .context("Setting password expiration policy failed")?;

        Ok(())
    }

    pub fn set_cannot_change_password(&mut self, user_dn: &str, cannot_change: bool) -> Result<()> {
        // This requires setting ACLs, which is complex in LDAP
        // For now, we'll modify the userAccountControl (simplified)
        let uac_value = if cannot_change {
            "66112" // NORMAL_ACCOUNT | PASSWD_CANT_CHANGE
        } else {
            "512" // NORMAL_ACCOUNT
        };

        let mut values = HashSet::new();
        values.insert(uac_value);
        let mods = vec![
            ldap3::Mod::Replace("userAccountControl", values),
        ];

        self.connection.get_conn()
            .modify(user_dn, mods)
            .context("Failed to set password change restriction")?
            .success()
            .context("Setting password change restriction failed")?;

        Ok(())
    }
}
