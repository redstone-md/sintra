//! Answers music and volume commands in milliseconds, before the LLM is called.

use crate::application::grammar::{Grammar, LexiconGrammar};
use crate::domain::intent::FastIntent;
use sintra_shared::Locale;

/// Tries the grammar of the utterance's script first, then the other one, so mixed
/// phrases such as "включи lofi" still parse.
pub struct FastPath {
    russian: Box<dyn Grammar>,
    english: Box<dyn Grammar>,
}

impl Default for FastPath {
    fn default() -> Self {
        Self {
            russian: Box::new(LexiconGrammar::russian()),
            english: Box::new(LexiconGrammar::english()),
        }
    }
}

impl FastPath {
    /// Parses addressed, normalized text. `None` means the agent should handle it.
    pub fn parse(&self, text: &str) -> Option<FastIntent> {
        let (first, second) = match Locale::detect(text) {
            Locale::Ru => (&self.russian, &self.english),
            Locale::En => (&self.english, &self.russian),
        };
        first.parse(text).or_else(|| second.parse(text))
    }
}

#[cfg(test)]
mod tests {
    use super::FastPath;
    use crate::domain::addressing::Addressing;
    use crate::domain::intent::{FastIntent, VolumeChange};
    use sintra_media::{MusicQuery, SourceKind};

    fn parse(utterance: &str) -> Option<FastIntent> {
        FastPath::default().parse(&Addressing::default().resolve(utterance).text)
    }

    fn play(text: &str, source: Option<SourceKind>) -> Option<FastIntent> {
        Some(FastIntent::Play(MusicQuery {
            text: text.into(),
            source,
        }))
    }

    #[test]
    fn play_requests_keep_the_query_and_the_named_source() {
        assert_eq!(parse("Синтра, включи джаз"), play("джаз", None));
        assert_eq!(
            parse("Синтра, поставь рок на радио"),
            play("рок", Some(SourceKind::Radio))
        );
        assert_eq!(
            parse("включи кино со спотифая"),
            play("кино", Some(SourceKind::Spotify))
        );
        assert_eq!(
            parse("Sintra, play some lofi on the radio"),
            play("some lofi", Some(SourceKind::Radio))
        );
        assert_eq!(parse("включи lofi"), play("lofi", None));
    }

    #[test]
    fn volume_commands_follow_assistant_semantics() {
        let vol = |c| Some(FastIntent::Volume(c));
        assert_eq!(parse("Синтра, погромче"), vol(VolumeChange::Step(10)));
        assert_eq!(parse("сделай чуть тише"), vol(VolumeChange::Step(-5)));
        assert_eq!(parse("намного громче"), vol(VolumeChange::Step(25)));
        assert_eq!(parse("громкость сорок"), vol(VolumeChange::Set(40)));
        assert_eq!(
            parse("поставь громкость на семь"),
            vol(VolumeChange::Set(70))
        );
        assert_eq!(parse("turn it down a bit"), vol(VolumeChange::Step(-5)));
        assert_eq!(parse("включи звук"), vol(VolumeChange::Unmute));
    }

    #[test]
    fn transport_commands_and_open_questions() {
        assert_eq!(parse("Синтра, пауза"), Some(FastIntent::Pause));
        assert_eq!(parse("следующую песню, пожалуйста"), Some(FastIntent::Skip));
        assert_eq!(parse("what's playing"), Some(FastIntent::NowPlaying));
        assert_eq!(parse("Синтра, какая завтра погода?"), None);
    }
}
