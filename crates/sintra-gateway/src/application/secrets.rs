//! Stores provider keys and channel tokens entered in the dashboard.

use crate::domain::error::GatewayError;
use sintra_config::{SecretName, SecretStore};
use std::sync::Arc;

/// `/secrets` use cases. Values are write-only.
pub struct SecretService {
    secrets: Arc<SecretStore>,
}

impl SecretService {
    /// Creates the service over the key store.
    pub fn new(secrets: Arc<SecretStore>) -> Self {
        Self { secrets }
    }

    /// Stores a key in the secrets file.
    pub fn set(&self, name: &str, value: &str) -> Result<(), GatewayError> {
        if !SecretName::is_storable(name) {
            return Err(GatewayError::InvalidSecretName);
        }
        let name = SecretName::parse(name).ok_or(GatewayError::InvalidSecretName)?;
        let value = value.trim();
        if value.is_empty() {
            return Err(GatewayError::EmptySecret);
        }
        self.secrets.set(&name, value).map_err(storage)
    }

    /// Removes a key from the secrets file.
    pub fn remove(&self, name: &str) -> Result<(), GatewayError> {
        let name = SecretName::parse(name).ok_or(GatewayError::InvalidSecretName)?;
        self.secrets.remove(&name).map_err(storage)
    }
}

fn storage(error: sintra_config::SecretError) -> GatewayError {
    tracing::error!(%error, "cannot save a key");
    GatewayError::Storage("cannot save the secrets file".into())
}
