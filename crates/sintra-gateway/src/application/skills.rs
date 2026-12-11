//! `/skills`: list, write and edit workspace skills, install from GitHub
//! after a confirmed preview, remove, and the skills switched on per
//! conversation.

use crate::domain::error::GatewayError;
use crate::domain::extensions::{
    DeactivateRequest, InstallRequest, InstallResponse, SkillDetailDto, SkillDto,
};
use sintra_shared::DomainError;
use sintra_skills::{
    ActiveSkills, ConversationSkills, Skill, SkillCatalog, SkillDraft, SkillEditor, SkillInstaller,
    SkillMeta, SkillTier,
};
use std::sync::Arc;

/// Skill use cases for the owner.
pub struct SkillService {
    catalog: Arc<SkillCatalog>,
    installer: SkillInstaller,
    editor: SkillEditor,
    active: Arc<ActiveSkills>,
}

impl SkillService {
    /// Creates the service.
    pub fn new(
        catalog: Arc<SkillCatalog>,
        installer: SkillInstaller,
        active: Arc<ActiveSkills>,
    ) -> Self {
        Self {
            editor: SkillEditor::new(catalog.clone()),
            catalog,
            installer,
            active,
        }
    }

    /// Every conversation with a skill on.
    pub async fn active(&self) -> Result<Vec<ConversationSkills>, GatewayError> {
        self.active.all().await.map_err(state_error)
    }

    /// Switches a skill, or all of them, off in one conversation, and
    /// returns what stays on everywhere.
    pub async fn deactivate(
        &self,
        request: DeactivateRequest,
    ) -> Result<Vec<ConversationSkills>, GatewayError> {
        self.active
            .deactivate(&request.conversation, request.name.as_deref())
            .await
            .map_err(state_error)?;
        self.active().await
    }

    /// Every skill, with its install source and lock state.
    pub fn list(&self) -> Vec<SkillDto> {
        self.catalog
            .list()
            .into_iter()
            .map(|skill| self.summary(skill))
            .collect()
    }

    /// One skill with its instructions, switched off or not.
    pub fn get(&self, name: &str) -> Result<SkillDetailDto, GatewayError> {
        Ok(self.detail(self.catalog.find(name)?))
    }

    /// Creates a workspace skill.
    pub fn create(&self, draft: SkillDraft) -> Result<SkillDetailDto, GatewayError> {
        Ok(self.detail(self.editor.create(draft)?))
    }

    /// Saves a workspace skill, renaming it when the name changed.
    pub fn update(&self, name: &str, draft: SkillDraft) -> Result<SkillDetailDto, GatewayError> {
        Ok(self.detail(self.editor.update(name, draft)?))
    }

    /// Copies a skill into the workspace, where it can be edited.
    pub fn copy(&self, name: &str, new_name: Option<&str>) -> Result<SkillDetailDto, GatewayError> {
        Ok(self.detail(self.editor.copy(name, new_name)?))
    }

    fn summary(&self, skill: SkillMeta) -> SkillDto {
        SkillDto {
            source: self.installer.locked_source(&skill.name),
            lock: self.installer.lock_state(&skill.name),
            editable: skill.tier == SkillTier::Workspace,
            enabled: skill.enabled,
            name: skill.name,
            description: skill.description,
            tier: skill.tier,
        }
    }

    fn detail(&self, skill: Skill) -> SkillDetailDto {
        SkillDetailDto {
            summary: self.summary(skill.meta),
            body: skill.body,
        }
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

    /// Deletes a workspace skill or removes an installed one.
    pub fn remove(&self, name: &str) -> Result<(), GatewayError> {
        if self.editor.is_editable(name) {
            return Ok(self.editor.delete(name)?);
        }
        Ok(self.installer.remove(name)?)
    }
}

fn state_error(error: DomainError) -> GatewayError {
    tracing::error!(%error, "active skills storage failed");
    GatewayError::Storage("cannot read or change the active skills".into())
}
