//! `acl.toml` as a whole: the rule policy and the directory of people.

use crate::domain::account::Account;
use crate::domain::acl_file::AclFile;
use crate::domain::directory::{Directory, GUEST_PREFIX, Person};
use crate::domain::error::PolicyError;
use crate::domain::policy::AclPolicy;
use crate::domain::principal::Role;
use sintra_shared::PrincipalId;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// The parsed `acl.toml`.
#[derive(Debug, Clone, Default)]
pub struct Acl {
    /// Ordered tool rules.
    pub policy: AclPolicy,
    /// People and their channel accounts.
    pub directory: Directory,
}

impl Acl {
    /// File name looked up beside `sintra.toml`.
    pub const FILE_NAME: &str = "acl.toml";

    /// The default `acl.toml` path for a configuration file.
    pub fn beside(config_path: &Path) -> PathBuf {
        config_path.with_file_name(Self::FILE_NAME)
    }

    /// What applies without a file: only the owner may use tools, and no
    /// channel account is known, so channel messages are ignored.
    pub fn owner_only() -> Self {
        Self {
            policy: AclPolicy::owner_only(),
            directory: Directory::new(),
        }
    }

    /// Reads and validates the file; `Ok(None)` when it does not exist.
    pub fn load(path: &Path) -> Result<Option<Self>, PolicyError> {
        match std::fs::read_to_string(path) {
            Ok(text) => Self::from_toml(&text).map(Some),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(source) => Err(PolicyError::Read {
                path: path.display().to_string(),
                source,
            }),
        }
    }

    /// Parses and validates TOML text. Unknown keys, empty or repeated person
    /// ids, malformed accounts and an account listed twice are rejected.
    pub fn from_toml(text: &str) -> Result<Self, PolicyError> {
        let raw = AclFile::parse(text)?;
        let mut directory = Directory::new();
        let mut ids = HashSet::new();
        for person in raw.people {
            let id = person.id.trim();
            if id.is_empty() || id != person.id {
                return Err(PolicyError::Person(format!(
                    "person id {:?} must be non-empty without surrounding spaces",
                    person.id
                )));
            }
            if id.starts_with(GUEST_PREFIX) {
                return Err(PolicyError::Person(format!(
                    "person id {id:?} must not start with {GUEST_PREFIX:?}"
                )));
            }
            if !ids.insert(id.to_owned()) {
                return Err(PolicyError::Person(format!("person id {id:?} is repeated")));
            }
            let mut accounts = Vec::with_capacity(person.accounts.len());
            for raw_account in &person.accounts {
                let account = Account::parse(raw_account)?;
                if directory.knows(&account) || accounts.contains(&account) {
                    return Err(PolicyError::Account {
                        account: raw_account.clone(),
                        reason: "listed twice",
                    });
                }
                accounts.push(account);
            }
            let entry = Person {
                id: PrincipalId::new(id),
                name: display_name(person.name.as_deref()),
                roles: roles(person.roles),
                locale: person.locale,
                timezone: person.timezone.map(|zone| zone.trim().to_owned()),
            };
            directory.add_person(entry, accounts);
        }
        if let Some(guests) = raw.guests {
            directory.allow_guests(roles(guests.roles));
        }
        Ok(Self {
            policy: AclPolicy::compile(raw.rules)?,
            directory,
        })
    }
}

/// A display name without surrounding spaces; blank means none.
fn display_name(name: Option<&str>) -> Option<String> {
    name.map(str::trim)
        .filter(|n| !n.is_empty())
        .map(str::to_owned)
}

fn roles(names: Vec<String>) -> Vec<Role> {
    names.into_iter().map(Role::new).collect()
}
