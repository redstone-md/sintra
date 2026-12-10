//! The voice a room speaks with: the answered person's choice, else the
//! room's, else the engine's default for the language.

use super::{Requester, Room};
use sintra_shared::{DomainError, Locale};
use sintra_voice::{VoiceChange, VoicePreferences, VoiceReport, VoiceStyle};

impl Room {
    /// What the engine is asked for when answering `to` in this room.
    pub(super) async fn voice_style(&self, locale: Locale, to: Option<u64>) -> VoiceStyle {
        let person = to.map(|user| self.person_key(user)).unwrap_or_default();
        self.settings
            .preferences
            .style(locale, &person, &self.room_key())
            .await
    }

    /// Changes the voice for the requester, or for everyone here with `room`.
    pub(super) async fn change_voice(
        &self,
        change: &VoiceChange,
        room: bool,
        requester: &Requester,
    ) -> Result<VoiceReport, DomainError> {
        let key = if room {
            self.room_key()
        } else {
            self.person_key(requester.user)
        };
        self.settings
            .preferences
            .change(&key, requester.locale, change)
            .await
    }

    fn person_key(&self, user: u64) -> String {
        VoicePreferences::person_key(self.live.channel.as_str(), &user.to_string())
    }

    fn room_key(&self) -> String {
        VoicePreferences::room_key(self.live.channel.as_str(), &self.channel.to_string())
    }
}
