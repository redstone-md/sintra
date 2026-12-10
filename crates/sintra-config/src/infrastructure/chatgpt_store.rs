//! The ChatGPT sign-in, kept in its own file beside `sintra.toml`.

use crate::domain::chatgpt::ChatgptTokens;
use crate::infrastructure::atomic::write_atomic;
use crate::infrastructure::secret_store::SecretError;
use std::path::{Path, PathBuf};

/// Reads and writes `chatgpt-auth.json` with mode 0600. The file is read on
/// every call, so a `sintra auth login` in another process applies at once.
#[derive(Debug, Clone)]
pub struct ChatgptAuthStore {
    path: PathBuf,
}

impl ChatgptAuthStore {
    /// File name used next to `sintra.toml`.
    pub const FILE_NAME: &str = "chatgpt-auth.json";

    /// The store beside a configuration file.
    pub fn beside(config_path: &Path) -> Self {
        Self::at(config_path.with_file_name(Self::FILE_NAME))
    }

    /// The store at an explicit path.
    pub fn at(path: PathBuf) -> Self {
        Self { path }
    }

    /// The file.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The stored tokens, or `None` when nobody is signed in.
    pub fn load(&self) -> Result<Option<ChatgptTokens>, SecretError> {
        let text = match std::fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(self.read_error(e.to_string())),
        };
        // serde_json quotes offending values, which could be a token, so only
        // the position is reported.
        serde_json::from_str(&text).map(Some).map_err(|e| {
            self.read_error(format!(
                "invalid JSON at line {} column {}",
                e.line(),
                e.column()
            ))
        })
    }

    /// Replaces the stored tokens.
    pub fn save(&self, tokens: &ChatgptTokens) -> Result<(), SecretError> {
        let text = serde_json::to_string_pretty(tokens).map_err(|e| self.write_error(e.into()))?;
        write_atomic(&self.path, &text, Some(0o600)).map_err(|e| self.write_error(e))
    }

    /// Signs out: removes the file. Removing a missing file succeeds.
    pub fn clear(&self) -> Result<(), SecretError> {
        match std::fs::remove_file(&self.path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(self.write_error(e)),
        }
    }

    fn read_error(&self, reason: String) -> SecretError {
        SecretError::Read {
            path: self.path.display().to_string(),
            reason,
        }
    }

    fn write_error(&self, source: std::io::Error) -> SecretError {
        SecretError::Write {
            path: self.path.display().to_string(),
            source,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ChatgptAuthStore;
    use crate::domain::chatgpt::ChatgptTokens;

    #[test]
    fn tokens_round_trip_privately_and_errors_hide_them() {
        let dir = tempfile::tempdir().unwrap();
        let store = ChatgptAuthStore::beside(&dir.path().join("sintra.toml"));
        assert_eq!(store.load().unwrap(), None);
        let tokens = ChatgptTokens {
            access_token: "a".into(),
            refresh_token: "r".into(),
            expires_at: 42,
            account_id: "acc".into(),
            email: None,
            plan: None,
        };
        store.save(&tokens).unwrap();
        assert_eq!(store.load().unwrap(), Some(tokens));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(store.path())
                .unwrap()
                .permissions()
                .mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        std::fs::write(
            store.path(),
            r#"{"access_token":"tok_leak","expires_at":"x"}"#,
        )
        .unwrap();
        let error = store.load().unwrap_err().to_string();
        assert!(!error.contains("tok_leak"), "{error}");
        store.clear().unwrap();
        store.clear().unwrap();
        assert_eq!(store.load().unwrap(), None);
    }
}
