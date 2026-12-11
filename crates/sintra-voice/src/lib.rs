//! Voice domain.
//!
//! A transcript from any voice channel first passes [`Addressing`] (was Sintra
//! spoken to?), then the [`FastPath`] (a music or volume command answered in
//! milliseconds without the LLM). Timer phrases are read by the
//! [`TimerGrammar`] and answered by the scheduler. Everything else goes to the
//! agent; the [`VoiceRouter`] applies the listening modes on top, and
//! [`VoiceRouter::react`] the [`Conversation`] of the room: follow-ups
//! without the name, chat mode and interruptions.
//!
//! Audio reaches the speech engine through the [`SpeechPort`]: Discord's
//! 48 kHz stereo is turned into 16 kHz mono 20 ms frames by a
//! [`SpeakerPipeline`]. [`LoopbackSpeech`] stands in for the engine; the
//! [`SocketSpeech`] client talks to `sintra-speech`.
//!
//! [`VoicePreferences`] keep the voice and speaking rate each person or
//! room chose, which every spoken reply resolves into a [`VoiceStyle`].
//!
//! Spoken replies may carry expressive tags (`[радостно]`, `[whisper]`,
//! `[sound:bruh]`): the [`Markup`] reader turns them into [`Cue`]s, which
//! [`shape`] and the [`SoundBank`] (the soundpad, then synthesized tones)
//! make audible; [`strip_markup`] removes
//! them from text meant for a screen.
//!
//! [`VoiceMemory`] saves each room as a [`VoiceSnapshot`] so a restart can
//! rejoin it and bring its music back.

pub mod application;
pub mod domain;
pub mod infrastructure;

pub use application::audio::{Framer, SpeakerPipeline};
pub use application::dialogue::{Phrase, Reaction};
pub use application::expressive::{Audition, Clip, SoundBank, shape};
pub use application::fast_path::FastPath;
pub use application::interpreter::{Interpretation, PhraseInterpreter};
pub use application::memory::VoiceMemory;
pub use application::router::{VoiceDecision, VoiceRouter};
pub use application::timer::TimerGrammar;
pub use application::trial::{Heard, Spoken, VoiceTrial};
pub use application::voice_prefs::{SpeechDefaults, VoicePreferences};
pub use domain::addressing::{Addressed, Addressing};
pub use domain::clauses::{ClauseSplitter, clauses};
pub use domain::control::{VoiceCommand, VoiceControl};
pub use domain::conversation::{
    BargeInScope, Conversation, ConversationNotice, ConversationPolicy, FollowUpScope, is_speech,
};
pub use domain::expressive::{
    BREATH, Cue, Markup, Prosody, Tone, guide as expressive_guide, strip as strip_markup,
};
pub use domain::intent::{FastIntent, VolumeChange};
pub use domain::listen::ListenModes;
pub use domain::recording::{RecordAction, RecordingNotice, RecordingReport};
pub use domain::report::VoiceReport;
pub use domain::snapshot::{Rejoin, SavedTrack, VoiceSnapshot};
pub use domain::speech::{SpeechLink, SpeechPort, next_id};
pub use domain::timer::TimerIntent;
pub use domain::typed::JUNCTION;
pub use domain::voice_choice::{VoiceChange, VoicePreference, VoiceStyle, VoiceWish};
pub use infrastructure::speech::{LoopbackSpeech, SocketSpeech, SpeechCommand, SpeechProcess};
