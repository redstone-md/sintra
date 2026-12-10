//! Where the memory reads its settings: `[memory]` and `[agent.persona]`.

use sintra_config::{ConfigStore, MemoryConfig, PersonaConfig};

/// Live settings, read on every call so a dashboard save applies at once.
pub trait MemorySettings: Send + Sync {
    /// The `[memory]` section.
    fn memory(&self) -> MemoryConfig;

    /// The `[agent.persona]` section.
    fn persona(&self) -> PersonaConfig;
}

impl MemorySettings for ConfigStore {
    fn memory(&self) -> MemoryConfig {
        self.get().memory
    }

    fn persona(&self) -> PersonaConfig {
        self.get().agent.persona.clone()
    }
}

/// Fixed settings, for tests and tools that run without a configuration file.
impl MemorySettings for (MemoryConfig, PersonaConfig) {
    fn memory(&self) -> MemoryConfig {
        self.0
    }

    fn persona(&self) -> PersonaConfig {
        self.1.clone()
    }
}
