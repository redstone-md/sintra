//! Saves the owner's edits to `acl.toml` and applies them at once.

use crate::application::acl::Acl;
use crate::application::gate::ToolGate;
use crate::domain::acl_file::{AclFile, GuestsEntry, PersonEntry, RuleEntry};
use crate::domain::directory::Directory;
use crate::domain::error::PolicyError;
use crate::domain::names::{check_person, check_person_id, check_role, check_rules};
use crate::domain::policy::OWNER_ONLY;
use crate::infrastructure::acl_document::AclDocument;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// The top of an `acl.toml` the dashboard creates.
const NEW_FILE: &str = "# Who may talk to Sintra and which tools they may use. The dashboard\n\
# edits this file; configs/acl.example.toml explains every key.\n\n";

/// `acl.toml` on disk, and the live directory and gate built from it.
///
/// Every save validates the whole file, keeps the previous one as
/// `acl.toml.bak`, writes atomically and swaps the directory and policy the
/// running channels use, so no restart is needed.
pub struct AclStore {
    path: PathBuf,
    directory: Directory,
    gate: ToolGate,
    writing: Mutex<()>,
}

impl AclStore {
    /// A store for `path` that updates `directory` and `gate`, the ones the
    /// running services share.
    pub fn new(path: PathBuf, directory: Directory, gate: ToolGate) -> Self {
        Self {
            path,
            directory,
            gate,
            writing: Mutex::new(()),
        }
    }

    /// The file.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Whether the file exists yet.
    pub fn exists(&self) -> bool {
        self.path.is_file()
    }

    /// The entries as the file holds them; without a file, what applies:
    /// nobody listed and only the owner using tools.
    pub fn read(&self) -> Result<AclFile, PolicyError> {
        AclFile::parse(&self.text()?)
    }

    /// Adds a person, or updates the person `original`. An update keeps the
    /// id, because memory and reminders are stored under it.
    pub fn save_person(
        &self,
        original: Option<&str>,
        mut person: PersonEntry,
    ) -> Result<AclFile, PolicyError> {
        match original {
            Some(id) => person.id = id.to_owned(),
            None => check_person_id(&person.id)?,
        }
        check_person(&person)?;
        self.edit(|doc| doc.upsert_person(original, &person))
    }

    /// Removes the person `id`.
    pub fn remove_person(&self, id: &str) -> Result<AclFile, PolicyError> {
        self.edit(|doc| doc.remove_person(id))
    }

    /// Lets unknown senders in with `guests`' roles, or ignores them with `None`.
    pub fn set_guests(&self, guests: Option<GuestsEntry>) -> Result<AclFile, PolicyError> {
        if let Some(guests) = &guests {
            guests.roles.iter().try_for_each(|role| check_role(role))?;
        }
        self.edit(|doc| {
            doc.set_guests(guests.as_ref().map(|g| g.roles.as_slice()));
            Ok(())
        })
    }

    /// Replaces the ordered rules.
    pub fn set_rules(&self, rules: Vec<RuleEntry>) -> Result<AclFile, PolicyError> {
        check_rules(&rules)?;
        self.edit(|doc| doc.set_rules(&rules))
    }

    /// Applies the file as it is on disk now, after an edit by hand.
    pub fn reload(&self) -> Result<AclFile, PolicyError> {
        let _writing = self.writing.lock().unwrap_or_else(|e| e.into_inner());
        let text = self.text()?;
        self.apply(Acl::from_toml(&text)?);
        AclFile::parse(&text)
    }

    fn edit(
        &self,
        change: impl FnOnce(&mut AclDocument) -> Result<(), PolicyError>,
    ) -> Result<AclFile, PolicyError> {
        let _writing = self.writing.lock().unwrap_or_else(|e| e.into_inner());
        let before = self.text()?;
        let mut doc = AclDocument::parse(&before)?;
        change(&mut doc)?;
        let after = doc.text();
        let acl = Acl::from_toml(&after)?;
        let had_owner = Acl::from_toml(&before).is_ok_and(|old| old.directory.owner().is_some());
        if had_owner && acl.directory.owner().is_none() {
            return Err(PolicyError::LastOwner);
        }
        self.write(&after)?;
        self.apply(acl);
        AclFile::parse(&after)
    }

    fn text(&self) -> Result<String, PolicyError> {
        match std::fs::read_to_string(&self.path) {
            Ok(text) => Ok(text),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                Ok(format!("{NEW_FILE}{OWNER_ONLY}"))
            }
            Err(source) => Err(PolicyError::Read {
                path: self.path.display().to_string(),
                source,
            }),
        }
    }

    fn write(&self, text: &str) -> Result<(), PolicyError> {
        let failed = |source| PolicyError::Write {
            path: self.path.display().to_string(),
            source,
        };
        if self.path.is_file() {
            std::fs::copy(&self.path, self.backup_path()).map_err(failed)?;
        }
        sintra_shared::write_atomic(&self.path, text, None).map_err(failed)
    }

    /// `acl.toml.bak` beside the file.
    pub fn backup_path(&self) -> PathBuf {
        let mut name = OsString::from(self.path.as_os_str());
        name.push(".bak");
        PathBuf::from(name)
    }

    fn apply(&self, acl: Acl) {
        self.directory.replace(&acl.directory);
        self.gate.reload(acl.policy);
    }
}
