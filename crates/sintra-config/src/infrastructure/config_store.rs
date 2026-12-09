//! The live configuration and the file it came from.

use crate::domain::config::{Config, ConfigError};
use crate::infrastructure::atomic::write_atomic;
use std::path::{Path, PathBuf};
use std::sync::{Arc, PoisonError, RwLock};

/// Holds the current [`Config`] and saves replacements to `sintra.toml`.
#[derive(Debug)]
pub struct ConfigStore {
    path: PathBuf,
    current: RwLock<Arc<Config>>,
}

impl ConfigStore {
    /// Loads and validates the file.
    pub fn load(path: &Path) -> Result<Self, ConfigError> {
        let config = Config::load(path)?;
        Ok(Self::new(path.to_path_buf(), config))
    }

    /// Wraps an already loaded configuration that lives at `path`.
    pub fn new(path: PathBuf, config: Config) -> Self {
        Self {
            path,
            current: RwLock::new(Arc::new(config)),
        }
    }

    /// The file.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The current configuration.
    pub fn get(&self) -> Arc<Config> {
        self.current
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Validates `config`, writes it to the file and makes it current. Comments
    /// in the old file are not kept.
    pub fn replace(&self, config: Config) -> Result<Arc<Config>, ConfigError> {
        let text = config.to_toml()?;
        let mut current = self.current.write().unwrap_or_else(PoisonError::into_inner);
        write_atomic(&self.path, &text, None).map_err(|source| ConfigError::Write {
            path: self.path.display().to_string(),
            source,
        })?;
        *current = Arc::new(config);
        Ok(current.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::ConfigStore;
    use crate::domain::config::Config;

    const EXAMPLE: &str = include_str!("../../../../configs/sintra.example.toml");

    #[test]
    fn a_saved_config_reloads_identically() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sintra.toml");
        std::fs::write(&path, EXAMPLE).unwrap();
        let store = ConfigStore::load(&path).unwrap();
        let mut config = (*store.get()).clone();
        config.voice.volume_ceiling = 80;
        config.llm.providers[0].preset = Some("nvidia".into());
        store.replace(config.clone()).unwrap();
        assert_eq!(Config::load(&path).unwrap(), config);
    }

    #[test]
    fn an_invalid_config_leaves_the_file_alone() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sintra.toml");
        std::fs::write(&path, EXAMPLE).unwrap();
        let store = ConfigStore::load(&path).unwrap();
        let mut config = (*store.get()).clone();
        config.llm.providers.clear();
        assert!(store.replace(config).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), EXAMPLE);
    }
}
