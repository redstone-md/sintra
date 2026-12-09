//! Provider keys entered in the dashboard, kept out of `sintra.toml`.

use crate::domain::secret::{SecretName, SecretSource};
use crate::infrastructure::atomic::write_atomic;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{PoisonError, RwLock};

/// Why the secrets file could not be used.
#[derive(Debug, thiserror::Error)]
pub enum SecretError {
    /// The file exists but cannot be read or parsed.
    #[error("cannot read secrets file {path}: {reason}")]
    Read {
        /// The file.
        path: String,
        /// What went wrong.
        reason: String,
    },
    /// The file could not be written.
    #[error("cannot write secrets file {path}: {source}")]
    Write {
        /// The file.
        path: String,
        /// The I/O error.
        source: std::io::Error,
    },
}

/// Keys from the process environment and from a TOML file of `NAME = "value"`
/// lines, written with mode 0600. The environment wins, so a deployment can pin
/// a key that the dashboard cannot override.
#[derive(Debug)]
pub struct SecretStore {
    path: PathBuf,
    values: RwLock<BTreeMap<String, String>>,
}

impl SecretStore {
    /// File name used next to `sintra.toml`.
    pub const FILE_NAME: &str = "sintra.secrets.toml";

    /// The default secrets path for a configuration file.
    pub fn beside(config_path: &Path) -> PathBuf {
        config_path.with_file_name(Self::FILE_NAME)
    }

    /// Loads the file; a missing file is an empty store.
    pub fn load(path: &Path) -> Result<Self, SecretError> {
        let values = match std::fs::read_to_string(path) {
            Ok(text) => toml::from_str(&text).map_err(|e| parse_error(path, &text, &e))?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => BTreeMap::new(),
            Err(e) => return Err(read_error(path, e)),
        };
        Ok(Self {
            path: path.to_path_buf(),
            values: RwLock::new(values),
        })
    }

    /// The key value, from the environment first.
    pub fn get(&self, name: &str) -> Option<String> {
        match std::env::var(name) {
            Ok(value) if !value.is_empty() => Some(value),
            _ => self.read().get(name).cloned(),
        }
    }

    /// Where the key is set, without revealing it.
    pub fn source(&self, name: &str) -> Option<SecretSource> {
        if std::env::var_os(name).is_some_and(|v| !v.is_empty()) {
            Some(SecretSource::Env)
        } else if self.read().contains_key(name) {
            Some(SecretSource::File)
        } else {
            None
        }
    }

    /// Stores a non-empty key in the file.
    pub fn set(&self, name: &SecretName, value: &str) -> Result<(), SecretError> {
        self.update(|values| {
            values.insert(name.as_str().to_owned(), value.to_owned());
        })
    }

    /// Removes a key from the file; the environment is not touched.
    pub fn remove(&self, name: &SecretName) -> Result<(), SecretError> {
        self.update(|values| {
            values.remove(name.as_str());
        })
    }

    fn update(
        &self,
        change: impl FnOnce(&mut BTreeMap<String, String>),
    ) -> Result<(), SecretError> {
        let mut values = self.values.write().unwrap_or_else(PoisonError::into_inner);
        let mut next = values.clone();
        change(&mut next);
        let text = toml::to_string(&next).map_err(|e| SecretError::Write {
            path: self.path.display().to_string(),
            source: std::io::Error::other(e),
        })?;
        write_atomic(&self.path, &text, Some(0o600)).map_err(|source| SecretError::Write {
            path: self.path.display().to_string(),
            source,
        })?;
        *values = next;
        Ok(())
    }

    fn read(&self) -> std::sync::RwLockReadGuard<'_, BTreeMap<String, String>> {
        self.values.read().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Names the line only: the parser's own message quotes the line, which would
/// print a key to the log.
fn parse_error(path: &Path, text: &str, error: &toml::de::Error) -> SecretError {
    let reason = match error.span() {
        Some(span) => {
            let line = text[..span.start.min(text.len())].matches('\n').count() + 1;
            format!("invalid TOML on line {line}")
        }
        None => "invalid TOML".to_owned(),
    };
    read_error(path, reason)
}

fn read_error(path: &Path, reason: impl ToString) -> SecretError {
    SecretError::Read {
        path: path.display().to_string(),
        reason: reason.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::SecretStore;
    use crate::domain::secret::{SecretName, SecretSource};

    #[test]
    fn a_stored_key_survives_a_reload_and_stays_private() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(SecretStore::FILE_NAME);
        let name = SecretName::parse("SINTRA_TEST_STORED_KEY").unwrap();
        SecretStore::load(&path)
            .unwrap()
            .set(&name, "s3cret")
            .unwrap();

        let store = SecretStore::load(&path).unwrap();
        assert_eq!(store.get(name.as_str()).as_deref(), Some("s3cret"));
        assert_eq!(store.source(name.as_str()), Some(SecretSource::File));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        store.remove(&name).unwrap();
        assert_eq!(store.source(name.as_str()), None);
    }

    #[test]
    fn a_broken_file_is_reported_without_its_contents() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(SecretStore::FILE_NAME);
        std::fs::write(&path, "OK_KEY = \"a\"\nGROQ_API_KEY = \"gsk_secret_value\n").unwrap();
        let error = SecretStore::load(&path).unwrap_err().to_string();
        assert!(!error.contains("gsk_secret_value"), "{error}");
        assert!(error.contains("line 2"), "{error}");
    }
}
