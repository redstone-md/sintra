//! Moves what the dashboard and `sintra chat` kept under their own principal
//! ids (`dashboard`, `cli`) to the `acl.toml` owner they now act as: memory,
//! notes and lists, and scheduled jobs. Runs at every start; once moved,
//! nothing is left to move, so later runs change nothing.

use sintra_agent::SqliteHistory;
use sintra_identity::Directory;
use sintra_memory::MemoryService;
use sintra_scheduler::{JobFilter, JobStore};
use sintra_shared::{DomainError, PrincipalId, StateStore};

/// Principal ids the dashboard and `sintra chat` used before.
const LEGACY_IDS: [&str; 2] = ["dashboard", "cli"];
/// Runtime-state scopes kept per person, as `<kind>/<person>`.
const PERSONAL_SCOPES: [&str; 2] = ["notes", "lists"];

/// The move from the old ids to the owner.
pub struct LegacyOwner {
    owner: PrincipalId,
    legacy: Vec<PrincipalId>,
}

impl LegacyOwner {
    /// `None` when `acl.toml` lists no owner. An old id that a listed person
    /// uses is that person's and is left alone.
    pub fn new(directory: &Directory) -> Option<Self> {
        let owner = directory.owner()?.id.clone();
        let legacy = LEGACY_IDS
            .map(PrincipalId::new)
            .into_iter()
            .filter(|id| directory.person(id).is_none())
            .collect();
        Some(Self { owner, legacy })
    }

    /// Moves everything kept in `history`'s database. Failures are logged:
    /// the old records stay and the next start tries again.
    pub async fn adopt(&self, history: &SqliteHistory, memory: &MemoryService) {
        for legacy in &self.legacy {
            let moved = [
                ("memory", memory.adopt(legacy, &self.owner).await),
                ("state", self.state(&history.state(), legacy).await),
                ("jobs", self.jobs(&history.jobs(), legacy).await),
            ];
            for (what, result) in moved {
                match result {
                    Ok(0) => {}
                    Ok(records) => {
                        tracing::info!(from = %legacy, to = %self.owner, what, records, "moved to the acl owner");
                    }
                    Err(error) => {
                        tracing::warn!(from = %legacy, what, %error, "cannot move to the acl owner");
                    }
                }
            }
        }
    }

    /// Notes and lists. A list whose name the owner already uses stays
    /// under the old id rather than overwrite theirs.
    async fn state(
        &self,
        state: &dyn StateStore,
        legacy: &PrincipalId,
    ) -> Result<usize, DomainError> {
        let mut moved = 0;
        for kind in PERSONAL_SCOPES {
            let from = format!("{kind}/{legacy}");
            let to = format!("{kind}/{}", self.owner);
            let taken = state.load(&to, None).await?;
            for entry in state.load(&from, None).await? {
                if taken.iter().any(|t| t.key == entry.key) {
                    continue;
                }
                state.save(&to, &entry.key, entry.value).await?;
                state.remove(&from, &entry.key).await?;
                moved += 1;
            }
        }
        Ok(moved)
    }

    /// Jobs the old id made or receives.
    async fn jobs(&self, jobs: &dyn JobStore, legacy: &PrincipalId) -> Result<usize, DomainError> {
        let filter = JobFilter {
            person: Some(legacy.clone()),
            active_only: false,
        };
        let found = jobs.list(&filter).await?;
        for mut job in found.iter().cloned() {
            if &job.owner.id == legacy {
                job.owner.id = self.owner.clone();
            }
            if &job.recipient == legacy {
                job.recipient = self.owner.clone();
            }
            jobs.update(&job).await?;
        }
        Ok(found.len())
    }
}
