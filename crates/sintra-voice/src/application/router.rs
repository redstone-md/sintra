//! Decides what a final transcript in a voice room leads to.

use crate::application::fast_path::FastPath;
use crate::domain::addressing::{Addressed, Addressing};
use crate::domain::intent::FastIntent;
use crate::domain::listen::ListenModes;
use crate::domain::normalize::normalize;
use sintra_media::MusicQuery;

/// The outcome for one transcript.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VoiceDecision {
    /// Not meant for the assistant; dropped without keeping the text.
    Ignore,
    /// Only the name was said ("Синтра…"): the speaker's next phrase counts
    /// as addressed, like after a wake word.
    Listen,
    /// A music, volume or transport command, run without the LLM.
    Fast(FastIntent),
    /// Anything else, for an agent turn.
    Agent {
        /// The phrase without the call and the name.
        text: String,
        /// Whether the name was spoken.
        addressed: bool,
    },
}

/// Applies the listening modes, [`Addressing`] and the [`FastPath`].
pub struct VoiceRouter {
    pub(crate) addressing: Addressing,
    fast_path: FastPath,
    pub(crate) modes: ListenModes,
}

impl VoiceRouter {
    /// A router over the configured names and modes.
    pub fn new(addressing: Addressing, fast_path: FastPath, modes: ListenModes) -> Self {
        Self {
            addressing,
            fast_path,
            modes,
        }
    }

    /// The active listening modes.
    pub fn modes(&self) -> ListenModes {
        self.modes
    }

    /// The decision for a final transcript. `armed` is true when the speaker
    /// said the wake word or the bare name just before.
    pub fn decide(&self, transcript: &str, armed: bool) -> VoiceDecision {
        self.decide_addressed(self.addressing.resolve_spoken(transcript), armed)
    }

    /// [`Self::decide`] for a transcript already matched against the name.
    pub(crate) fn decide_addressed(&self, addressed: Addressed, armed: bool) -> VoiceDecision {
        let triggered = (self.modes.addressed && addressed.by_name)
            || (self.modes.wake && armed)
            || self.modes.open;
        if !triggered {
            return VoiceDecision::Ignore;
        }
        if addressed.text.is_empty() {
            return if addressed.by_name {
                VoiceDecision::Listen
            } else {
                VoiceDecision::Ignore
            };
        }
        match self.fast_path.parse(&addressed.text) {
            Some(intent) => VoiceDecision::Fast(intent),
            None => VoiceDecision::Agent {
                text: addressed.text,
                addressed: addressed.by_name,
            },
        }
    }
}

impl VoiceRouter {
    /// A play request typed in a chat and already addressed to the assistant
    /// ("включи 9 грамм тень", "play lofi"), read by the same grammar as
    /// speech. Only play commands qualify: other typed phrases go to the
    /// agent. A link keeps its exact spelling, which normalizing would lose.
    pub fn typed_play(&self, text: &str) -> Option<MusicQuery> {
        let FastIntent::Play(mut query) = self.fast_path.parse(&normalize(text))? else {
            return None;
        };
        if let Some(link) = text
            .split_whitespace()
            .find(|w| w.starts_with("https://") || w.starts_with("http://"))
        {
            query.text = link.to_owned();
        }
        Some(query)
    }
}

#[cfg(test)]
mod tests {
    use super::{VoiceDecision, VoiceRouter};
    use crate::domain::intent::{FastIntent, VolumeChange};
    use crate::domain::listen::ListenModes;
    use crate::{Addressing, FastPath};

    fn router(modes: ListenModes) -> VoiceRouter {
        VoiceRouter::new(Addressing::default(), FastPath::default(), modes)
    }

    #[test]
    fn addressed_commands_take_the_fast_path_and_questions_the_agent() {
        let r = router(ListenModes::default());
        assert_eq!(
            r.decide("синтра пауза", false),
            VoiceDecision::Fast(FastIntent::Pause)
        );
        assert_eq!(
            r.decide("погромче", true),
            VoiceDecision::Fast(FastIntent::Volume(VolumeChange::Step(10)))
        );
        assert_eq!(
            r.decide("sintra what is the weather", false),
            VoiceDecision::Agent {
                text: "what is the weather".into(),
                addressed: true
            }
        );
        assert_eq!(r.decide("синтра", false), VoiceDecision::Listen);
        // Production transcripts: a glued name and a name in a run-on phrase.
        let test = VoiceDecision::Agent {
            text: "тест".into(),
            addressed: true,
        };
        assert_eq!(r.decide("синтратест", false), test);
        assert_eq!(r.decide("не ставить синтра тест", false), test);
    }

    #[test]
    fn unaddressed_talk_is_ignored_unless_open() {
        assert_eq!(
            router(ListenModes::default()).decide("включи джаз", false),
            VoiceDecision::Ignore
        );
        let open = ListenModes {
            open: true,
            ..ListenModes::default()
        };
        assert!(matches!(
            router(open).decide("включи джаз", false),
            VoiceDecision::Fast(FastIntent::Play(_))
        ));
        let wake_only = ListenModes {
            wake: true,
            addressed: false,
            open: false,
        };
        assert_eq!(
            router(wake_only).decide("синтра стоп", false),
            VoiceDecision::Ignore
        );
    }

    #[test]
    fn typed_play_requests_skip_the_agent() {
        let r = router(ListenModes::default());
        assert_eq!(
            r.typed_play("Включи 9 грамм тень"),
            Some(sintra_media::MusicQuery::new("9 грамм тень"))
        );
        let link = "https://open.spotify.com/track/4uLU6hMCjMI75M1A2tKUQC?si=X";
        assert_eq!(
            r.typed_play(&format!("поставь {link}")),
            Some(sintra_media::MusicQuery::new(link))
        );
        assert_eq!(r.typed_play("погромче"), None);
        assert_eq!(r.typed_play("включи свет"), None);
        assert_eq!(r.typed_play("какая погода"), None);
    }
}
