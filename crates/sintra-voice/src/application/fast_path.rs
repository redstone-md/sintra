//! Answers music and volume commands in milliseconds, before the LLM is called.

use crate::application::grammar::{Grammar, LexiconGrammar};
use crate::application::recording_phrases;
use crate::application::timer::TimerGrammar;
use crate::application::voice_phrases;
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
    /// Parses addressed, normalized text. `None` means the agent should handle
    /// it. Timer phrases are `None` too: "поставь таймер на 5 минут" is not a
    /// play request; the channel host answers them through the scheduler.
    pub fn parse(&self, text: &str) -> Option<FastIntent> {
        if TimerGrammar.parse(text).is_some() {
            return None;
        }
        if let Some(action) = recording_phrases::parse(text) {
            return Some(FastIntent::Record(action));
        }
        if let Some(change) = voice_phrases::parse(text) {
            return Some(FastIntent::Voice(change));
        }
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

    fn vol(change: VolumeChange) -> Option<FastIntent> {
        Some(FastIntent::Volume(change))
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
            play("lofi", Some(SourceKind::Radio))
        );
        assert_eq!(parse("включи lofi"), play("lofi", None));
        assert_eq!(parse("включи радио"), play("", Some(SourceKind::Radio)));
        assert_eq!(
            parse("включи радио хип хоп"),
            play("хип хоп", Some(SourceKind::Radio))
        );
        assert_eq!(parse("can you play jazz please"), play("jazz", None));
        assert_eq!(parse("play please some jazz"), play("jazz", None));
    }

    #[test]
    fn titles_stay_whole() {
        assert_eq!(
            parse("play louder than words"),
            play("louder than words", None)
        );
        assert_eq!(parse("play up all night"), play("up all night", None));
        assert_eq!(
            parse("включи песню громче чем бомбы"),
            play("песню громче чем бомбы", None)
        );
        assert_eq!(
            parse("play video killed the radio star"),
            play("video killed the radio star", None)
        );
        assert_eq!(parse("включи радио гага"), play("радио гага", None));
        assert_eq!(
            parse("включи радио металлику"),
            play("радио металлику", None)
        );
        assert_eq!(parse("play thank you"), play("thank you", None));
        assert_eq!(
            parse("play don’t stop me now"),
            play("don't stop me now", None)
        );
        assert_eq!(
            parse("включи песню про синтру"),
            play("песню про синтру", None)
        );
    }

    #[test]
    fn devices_go_to_the_agent() {
        assert_eq!(parse("включи свет"), None);
        assert_eq!(parse("включи чайник"), None);
        assert_eq!(parse("turn on the lights"), None);
        assert_eq!(parse("turn on the tv"), None);
        assert_eq!(parse("turn on some jazz"), play("jazz", None));
    }

    /// «поставь себе вотчер хз, я походил» once started a music search.
    #[test]
    fn requests_that_are_not_music_go_to_the_agent() {
        assert_eq!(parse("поставь себе вотчер хз, я походил"), None);
        assert_eq!(parse("Синтра, поставь мне будильник на семь"), None);
        assert_eq!(parse("поставь вотчер на сайт"), None);
        assert_eq!(parse("поставь лайк этому посту"), None);
        assert_eq!(parse("включи джаз, потому что скучно"), None);
        assert_eq!(parse("put on a timer"), None);
        assert_eq!(parse("поставь джаз"), play("джаз", None));
        assert_eq!(parse("поставь Нойз МС"), play("нойз мс", None));
        assert_eq!(
            parse("включи что-нибудь весёлое"),
            play("что-нибудь веселое", None)
        );
        assert_eq!(parse("play daft punk"), play("daft punk", None));
    }

    #[test]
    fn volume_commands_follow_assistant_semantics() {
        assert_eq!(parse("Синтра, погромче"), vol(VolumeChange::Step(10)));
        assert_eq!(parse("включи погромче"), vol(VolumeChange::Step(10)));
        assert_eq!(parse("сделай чуть тише"), vol(VolumeChange::Step(-5)));
        assert_eq!(parse("намного громче"), vol(VolumeChange::Step(25)));
        assert_eq!(parse("turn it down a bit"), vol(VolumeChange::Step(-5)));
        assert_eq!(parse("turn it up"), vol(VolumeChange::Step(10)));
        assert_eq!(parse("включи звук"), vol(VolumeChange::Unmute));
    }

    #[test]
    fn numbers_set_or_step_the_volume() {
        assert_eq!(parse("громкость сорок"), vol(VolumeChange::Set(40)));
        assert_eq!(
            parse("поставь громкость на семь"),
            vol(VolumeChange::Set(7))
        );
        // Read as 30 % on a 0-10 scale before, then cut to the ceiling.
        assert_eq!(parse("синтра громкость 3"), vol(VolumeChange::Set(3)));
        assert_eq!(parse("громкость 5%"), vol(VolumeChange::Set(5)));
        assert_eq!(parse("volume 5 percent"), vol(VolumeChange::Set(5)));
        assert_eq!(parse("volume one hundred"), vol(VolumeChange::Set(100)));
        assert_eq!(parse("громкость 130"), vol(VolumeChange::Set(130)));
        assert_eq!(
            parse("убавь громкость на десять"),
            vol(VolumeChange::Step(-10))
        );
        assert_eq!(
            parse("turn the volume down by 5"),
            vol(VolumeChange::Step(-5))
        );
        assert_eq!(parse("сделай громче на 20"), vol(VolumeChange::Step(20)));
    }

    #[test]
    fn transport_commands_and_open_questions() {
        assert_eq!(parse("Синтра, пауза"), Some(FastIntent::Pause));
        assert_eq!(parse("Синтра - стоп"), Some(FastIntent::Stop));
        assert_eq!(parse("следующую песню, пожалуйста"), Some(FastIntent::Skip));
        assert_eq!(parse("включи пожалуйста джаз"), parse("включи джаз"));
        assert_eq!(parse("what's playing"), Some(FastIntent::NowPlaying));
        assert_eq!(parse("Синтра, какая завтра погода?"), None);
    }

    /// «Звук X» plays a soundpad sound; volume phrases with «звук» and a
    /// bare «включи звук» keep their old meaning.
    #[test]
    fn sound_phrases_name_a_soundpad_sound() {
        let sound = |name: &str| Some(FastIntent::Sound(name.to_owned()));
        assert_eq!(parse("Синтра, звук бадум-тсс"), sound("бадум-тсс"));
        assert_eq!(
            parse("сыграй звук грустный тромбон"),
            sound("грустный тромбон")
        );
        assert_eq!(parse("Sintra, play sound bruh"), sound("bruh"));
        assert_eq!(parse("включи звук"), vol(VolumeChange::Unmute));
        assert_eq!(parse("звук погромче"), vol(VolumeChange::Step(10)));
    }
}
