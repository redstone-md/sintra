//! Registration of the everyday tool groups switched on in `[tools]`.

use super::calc::{Calc, CurrencyConvert, RateCache};
use super::clock::WorldClock;
use super::common::geo::Geocoder;
use super::common::http::Http;
use super::notes::{ListKind, ListTool, NoteKind, NoteTool, PersonalStore};
use super::weather::{WeatherKind, WeatherTool};
use super::web::{HttpRequest, WebFetch, WebSearch};
use crate::application::registry::ToolRegistry;
use sintra_config::{ConfigStore, SecretStore, ToolGroup};
use sintra_memory::MemoryService;
use sintra_shared::{DomainError, StateStore};
use std::sync::Arc;

/// What the everyday tools need from the host.
#[derive(Clone)]
pub struct Everyday {
    /// The live configuration; `[tools]` settings are read on every call.
    pub config: Arc<ConfigStore>,
    /// Search API keys, read on every call.
    pub secrets: Arc<SecretStore>,
    /// Storage for notes and lists; without it the notes group is left out.
    pub state: Option<Arc<dyn StateStore>>,
    /// Profiles whose home city the weather uses when a question names no
    /// place; `None` without memory.
    pub memory: Option<Arc<MemoryService>>,
}

/// Registers the groups `[tools].groups` switches on, as configured now.
pub fn register_everyday(registry: &mut ToolRegistry, deps: Everyday) -> Result<(), DomainError> {
    let tools = deps.config.get().tools.clone();
    let http = Http::new()?;
    let geocoder = Arc::new(Geocoder::new(http.clone()));
    if tools.enabled(ToolGroup::Web) {
        registry.register(Arc::new(WebSearch::new(
            http.clone(),
            deps.config.clone(),
            deps.secrets.clone(),
        )));
        registry.register(Arc::new(WebFetch::new(deps.config.clone())?));
        registry.register(Arc::new(HttpRequest::new(deps.config.clone())?));
    }
    if tools.enabled(ToolGroup::Weather) {
        for kind in [WeatherKind::Now, WeatherKind::Forecast] {
            registry.register(Arc::new(WeatherTool::new(
                kind,
                http.clone(),
                geocoder.clone(),
                deps.config.clone(),
                deps.memory.clone(),
            )));
        }
    }
    if tools.enabled(ToolGroup::Calc) {
        registry.register(Arc::new(Calc));
        registry.register(Arc::new(CurrencyConvert::new(RateCache::new(http.clone()))));
    }
    if tools.enabled(ToolGroup::Clock) {
        registry.register(Arc::new(WorldClock::new(geocoder)));
    }
    if tools.enabled(ToolGroup::Notes)
        && let Some(state) = deps.state
    {
        let store = PersonalStore::new(state);
        for kind in [NoteKind::Add, NoteKind::List, NoteKind::Delete] {
            registry.register(Arc::new(NoteTool::new(kind, store.clone())));
        }
        for kind in [
            ListKind::Add,
            ListKind::Show,
            ListKind::Remove,
            ListKind::Clear,
        ] {
            registry.register(Arc::new(ListTool::new(kind, store.clone())));
        }
    }
    Ok(())
}
