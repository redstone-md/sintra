//! The starter pack: well-known meme sounds downloaded from MyInstants
//! when the owner asks for them (`sintra sounds seed` or the dashboard).
//! Nothing is downloaded on its own and no sound ships with Sintra: these
//! clips belong to their owners.

use super::fetcher::{FetchRequest, SoundFetcher, Target};
use serde::Serialize;

/// One starter sound: what to search for, the name and the aliases.
pub struct Starter {
    /// The MyInstants search.
    pub query: &'static str,
    /// The name it is stored under.
    pub name: &'static str,
    /// Russian and other names.
    pub aliases: &'static [&'static str],
}

const fn starter(
    query: &'static str,
    name: &'static str,
    aliases: &'static [&'static str],
) -> Starter {
    Starter {
        query,
        name,
        aliases,
    }
}

/// The starter pack. Laugh, sigh, fanfare and drum roll replace the
/// synthesized versions that sounded fake.
pub const STARTER: &[Starter] = &[
    starter(
        "ba dum tss",
        "ba dum tss",
        &["бадум-тсс", "rimshot", "барабан шутка"],
    ),
    starter(
        "sad trombone",
        "sad trombone",
        &["грустный тромбон", "провал", "fail"],
    ),
    starter("bruh", "bruh", &["брух", "бро"]),
    starter("vine boom", "vine boom", &["бум", "boom"]),
    starter("airhorn", "air horn", &["дудка", "горн"]),
    starter("crickets", "crickets", &["сверчки", "тишина"]),
    starter("sitcom laugh", "laugh", &["смех", "хаха", "смешок"]),
    starter("sigh", "sigh", &["вздох"]),
    starter("drum roll", "drumroll", &["барабанная дробь", "барабан"]),
    starter("tada", "fanfare", &["фанфары", "тада", "ta-da"]),
    starter("wow", "wow", &["вау", "ого"]),
    starter("applause", "applause", &["аплодисменты", "овации"]),
    starter("dun dun dun", "dun dun dun", &["драма", "дун дун дун"]),
    starter(
        "emotional damage",
        "emotional damage",
        &["эмоциональный урон"],
    ),
];

/// What a seed run did.
#[derive(Debug, Clone, Default, Serialize)]
pub struct SeedReport {
    /// Names added.
    pub added: Vec<String>,
    /// Names already in the soundpad.
    pub kept: Vec<String>,
    /// Names that could not be fetched, with the reason.
    pub failed: Vec<(String, String)>,
}

impl SoundFetcher {
    /// Downloads the starter sounds the soundpad does not have yet.
    pub async fn seed(&self) -> SeedReport {
        let mut report = SeedReport::default();
        for sound in STARTER {
            if self.soundpad().resolve(sound.name).is_some() {
                report.kept.push(sound.name.to_owned());
                continue;
            }
            let request = FetchRequest {
                name: Some(sound.name.to_owned()),
                aliases: sound.aliases.iter().map(|a| (*a).to_owned()).collect(),
                ..FetchRequest::new(Target::Query(sound.query.to_owned()))
            };
            match self.fetch(request).await {
                Ok(_) => report.added.push(sound.name.to_owned()),
                Err(error) => report
                    .failed
                    .push((sound.name.to_owned(), error.message().to_owned())),
            }
        }
        report
    }
}
