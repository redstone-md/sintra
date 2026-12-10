//! The dashboard's soundpad: list, preview, search the internet, fetch,
//! upload, rename and delete, as the owner who holds the gateway token.

use crate::domain::error::GatewayError;
use crate::domain::sounds::{FetchBody, SearchDto, SoundsDto};
use sintra_config::SecretStore;
use sintra_soundpad::{
    FetchRequest, NewSound, SeedReport, SoundChange, SoundEntry, SoundFetcher, SourceKind, Target,
};
use std::sync::Arc;
use std::time::Duration;

/// Name of the Freesound key.
const FREESOUND_KEY: &str = "FREESOUND_API_KEY";
/// Results of each kind a search returns.
const SEARCH_LIMIT: usize = 12;
/// Latest start of a video clip, in seconds.
const MAX_START: u64 = 3600;

/// `/sounds` use cases.
pub struct SoundService {
    fetcher: Arc<SoundFetcher>,
    secrets: Arc<SecretStore>,
}

impl SoundService {
    /// Creates the service.
    pub fn new(fetcher: Arc<SoundFetcher>, secrets: Arc<SecretStore>) -> Self {
        Self { fetcher, secrets }
    }

    /// Every sound, with files added by hand picked up first.
    pub fn list(&self) -> SoundsDto {
        let pad = self.fetcher.soundpad();
        pad.rescan();
        SoundsDto {
            dir: pad.dir().display().to_string(),
            max_seconds: pad.max_length().as_secs(),
            freesound: self.secrets.get(FREESOUND_KEY).is_some(),
            sounds: pad.list(),
        }
    }

    /// Local and internet matches of `query`.
    pub async fn search(&self, query: &str) -> Result<SearchDto, GatewayError> {
        let query = query.trim();
        if query.is_empty() || query.chars().count() > 100 {
            return Err(sound_error(sintra_shared::DomainError::invalid(
                "a search must be 1 to 100 characters",
            )));
        }
        Ok(SearchDto {
            soundpad: self.fetcher.soundpad().search(query, SEARCH_LIMIT),
            internet: self.fetcher.search(query, SEARCH_LIMIT).await,
        })
    }

    /// Downloads a sound into the soundpad.
    pub async fn fetch(&self, body: FetchBody) -> Result<SoundEntry, GatewayError> {
        let target = match (body.candidate, body.url, body.query) {
            (Some(candidate), None, None) => Target::Candidate(candidate),
            (None, Some(url), None) => Target::Url(url),
            (None, None, Some(query)) => Target::Query(query),
            _ => {
                return Err(sound_error(sintra_shared::DomainError::invalid(
                    "give exactly one of candidate, url and query",
                )));
            }
        };
        let request = FetchRequest {
            name: body.name.filter(|n| !n.trim().is_empty()),
            aliases: body.aliases,
            start: Duration::from_secs(body.start_seconds.min(MAX_START)),
            ..FetchRequest::new(target)
        };
        self.fetcher.fetch(request).await.map_err(sound_error)
    }

    /// Downloads the starter pack.
    pub async fn seed(&self) -> SeedReport {
        self.fetcher.seed().await
    }

    /// Stores an uploaded file.
    pub async fn upload(
        &self,
        name: &str,
        ext: &str,
        bytes: &[u8],
    ) -> Result<SoundEntry, GatewayError> {
        let sound = NewSound {
            name: name.to_owned(),
            source: SourceKind::Upload,
            ..NewSound::default()
        };
        let pad = self.fetcher.soundpad();
        pad.add(bytes, ext, sound).await.map_err(sound_error)
    }

    /// Renames a sound or replaces its aliases or tags.
    pub fn update(&self, id: &str, change: SoundChange) -> Result<SoundEntry, GatewayError> {
        self.fetcher
            .soundpad()
            .update(id, change)
            .map_err(sound_error)
    }

    /// Deletes a sound and its file.
    pub fn remove(&self, id: &str) -> Result<SoundEntry, GatewayError> {
        self.fetcher.soundpad().remove(id).map_err(sound_error)
    }

    /// The file of a sound and its MIME type.
    pub async fn audio(&self, id: &str) -> Result<(Vec<u8>, &'static str), GatewayError> {
        let (path, mime) = self.fetcher.soundpad().file(id).map_err(sound_error)?;
        let bytes = tokio::fs::read(&path)
            .await
            .map_err(|e| GatewayError::Storage(format!("{}: {e}", path.display())))?;
        Ok((bytes, mime))
    }
}

fn sound_error(error: sintra_shared::DomainError) -> GatewayError {
    GatewayError::Sound(error)
}
