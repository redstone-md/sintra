//! `/skills`: list, install from GitHub after a confirmed preview, remove.

use crate::domain::error::GatewayError;
use crate::domain::extensions::{InstallRequest, InstallResponse, SkillDto};
use sintra_skills::{SkillCatalog, SkillInstaller};
use std::sync::Arc;

/// Skill use cases for the owner.
pub struct SkillService {
    catalog: Arc<SkillCatalog>,
    installer: SkillInstaller,
}

impl SkillService {
    /// Creates the service.
    pub fn new(catalog: Arc<SkillCatalog>, installer: SkillInstaller) -> Self {
        Self { catalog, installer }
    }

    /// Every skill, with its install source and lock state.
    pub fn list(&self) -> Vec<SkillDto> {
        self.catalog
            .list()
            .into_iter()
            .map(|skill| SkillDto {
                source: self.installer.locked_source(&skill.name),
                lock: self.installer.lock_state(&skill.name),
                name: skill.name,
                description: skill.description,
                tier: skill.tier,
            })
            .collect()
    }

    /// A preview without `sha256`; with it, the install of exactly the
    /// previewed files.
    pub async fn install(&self, request: InstallRequest) -> Result<InstallResponse, GatewayError> {
        match request.sha256 {
            None => {
                let (preview, _) = self.installer.preview(&request.source).await?;
                Ok(InstallResponse {
                    preview,
                    installed: false,
                })
            }
            Some(sha256) => Ok(InstallResponse {
                preview: self.installer.install(&request.source, &sha256).await?,
                installed: true,
            }),
        }
    }

    /// Removes an installed skill.
    pub fn remove(&self, name: &str) -> Result<(), GatewayError> {
        Ok(self.installer.remove(name)?)
    }
}
