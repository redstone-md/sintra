//! Soundpad sounds asked for by name: `/sound`, «звук бадум-тсс» and the
//! `sound.play` tool. Tags inside a reply play through the speech queue
//! instead (see `expressive.rs`).

use super::Room;
use super::inputs;
use sintra_recording::LayerKey;
use sintra_voice::{VoiceReport, next_id};
use songbird::tracks::Track;
use std::time::Instant;

impl Room {
    /// Plays the sound `name` names: at once over speech and music when
    /// `over`, else after what Sintra is saying.
    pub(super) async fn play_sound(&self, name: &str, over: bool) -> VoiceReport {
        let bank = &self.settings.sounds;
        let Some(clip) = bank.clip(name).await else {
            return VoiceReport::NoSound(name.to_owned());
        };
        let title = bank
            .soundpad()
            .and_then(|pad| pad.resolve(name))
            .map_or_else(|| name.to_owned(), |sound| sound.name);
        if over {
            self.record_clip(LayerKey::Effects, &clip.pcm, clip.rate);
            // inputs::speech hands songbird 48 kHz, whatever the clip's rate.
            let track = Track::new(inputs::speech(&clip.pcm, clip.rate)).volume(1.0);
            let _handle = self.call.lock().await.play(track);
        } else {
            self.tts().push_ready(next_id(), clip, Instant::now());
            self.pump().await;
        }
        VoiceReport::SoundPlayed(title)
    }
}
