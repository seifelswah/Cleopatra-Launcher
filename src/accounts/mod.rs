use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

pub mod microsoft;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AccountKind {
    Offline,
    Microsoft,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Account {
    /// Stable account identifier. Offline accounts use their offline UUID;
    /// Microsoft accounts use the Minecraft profile ID.
    pub id: String,
    pub username: String,
    pub uuid: String,
    pub kind: AccountKind,
    #[serde(default)]
    pub skin_url: Option<String>,
}

impl Account {
    pub fn offline(username: &str) -> Result<Self, String> {
        if !crate::minecraft::launch::valid_username(username) {
            return Err("Offline names must be 3–16 letters, numbers, or underscores.".into());
        }
        let uuid = crate::minecraft::launch::offline_uuid(username)
            .simple()
            .to_string();
        Ok(Self {
            id: uuid.clone(),
            username: username.to_owned(),
            uuid,
            kind: AccountKind::Offline,
            skin_url: None,
        })
    }

    pub fn label(&self) -> &'static str {
        match self.kind {
            AccountKind::Offline => "Offline",
            AccountKind::Microsoft => "Microsoft",
        }
    }
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct AccountsFile {
    accounts: Vec<Account>,
    selected: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct AccountStore {
    pub accounts: Vec<Account>,
    pub selected: Option<String>,
}

impl AccountStore {
    pub fn selected_account(&self) -> Option<&Account> {
        let id = self.selected.as_deref()?;
        self.accounts.iter().find(|account| account.id == id)
    }

    pub fn add(&mut self, account: Account) {
        if let Some(existing) = self
            .accounts
            .iter_mut()
            .find(|existing| existing.id == account.id)
        {
            *existing = account.clone();
        } else {
            self.accounts.push(account.clone());
        }
        self.selected = Some(account.id);
    }

    pub fn remove(&mut self, id: &str) {
        self.accounts.retain(|account| account.id != id);
        if self.selected.as_deref() == Some(id) {
            self.selected = self.accounts.first().map(|account| account.id.clone());
        }
    }

    pub fn select(&mut self, id: &str) -> Result<(), String> {
        if !self.accounts.iter().any(|account| account.id == id) {
            return Err("That account is no longer saved.".into());
        }
        self.selected = Some(id.to_owned());
        Ok(())
    }
}

pub fn accounts_path(dirs: Option<&directories::ProjectDirs>) -> Option<PathBuf> {
    dirs.map(|dirs| dirs.config_dir().join("accounts.toml"))
}

pub fn load_store(dirs: Option<&directories::ProjectDirs>) -> Result<AccountStore, String> {
    let Some(path) = accounts_path(dirs) else {
        return Err("The launcher config directory is unavailable".into());
    };
    let content = match fs::read_to_string(&path) {
        Ok(content) => content,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(AccountStore::default())
        }
        Err(error) => return Err(format!("Read {}: {error}", path.display())),
    };
    let file: AccountsFile =
        toml::from_str(&content).map_err(|error| format!("Parse accounts file: {error}"))?;
    let mut ids = std::collections::HashSet::new();
    for account in &file.accounts {
        if account.id.is_empty() || !ids.insert(account.id.clone()) {
            return Err("Accounts file contains duplicate or empty account identifiers".into());
        }
        if !crate::minecraft::launch::valid_username(&account.username) {
            return Err(format!(
                "Account {} has an invalid username",
                account.username
            ));
        }
    }
    let selected = file
        .selected
        .filter(|id| file.accounts.iter().any(|account| &account.id == id));
    Ok(AccountStore {
        accounts: file.accounts,
        selected,
    })
}

pub fn save_store(
    dirs: Option<&directories::ProjectDirs>,
    store: &AccountStore,
) -> Result<(), String> {
    let Some(path) = accounts_path(dirs) else {
        return Err("The launcher config directory is unavailable".into());
    };
    let parent = path
        .parent()
        .ok_or_else(|| "Accounts path has no parent".to_owned())?;
    fs::create_dir_all(parent).map_err(|error| format!("Create {}: {error}", parent.display()))?;
    let bytes = toml::to_string_pretty(&AccountsFile {
        accounts: store.accounts.clone(),
        selected: store.selected.clone(),
    })
    .map_err(|error| format!("Serialize accounts: {error}"))?;
    let temp = path.with_extension("toml.tmp");
    fs::write(&temp, bytes).map_err(|error| format!("Write {}: {error}", temp.display()))?;
    fs::rename(&temp, &path).map_err(|error| format!("Replace {}: {error}", path.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_accounts_use_the_offline_uuid() {
        let account = Account::offline("Steve").expect("offline account");
        assert_eq!(account.uuid, "5627dd98e6be3c21b8a8e92344183641");
        assert_eq!(account.id, account.uuid);
        assert!(Account::offline("bad name").is_err());
    }

    #[test]
    fn selecting_and_removing_accounts_keeps_a_valid_selection() {
        let mut store = AccountStore::default();
        let first = Account::offline("Steve").expect("account");
        let second = Account::offline("Alex").expect("account");
        store.add(first.clone());
        store.add(second.clone());
        assert_eq!(store.selected.as_deref(), Some(second.id.as_str()));
        store.remove(&second.id);
        assert_eq!(store.selected.as_deref(), Some(first.id.as_str()));
        assert!(store.select("missing").is_err());
    }
}
