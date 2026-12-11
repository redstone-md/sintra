//! Which Discord user each SSRC belongs to. Audio is attributed only
//! through a mapping Discord announced on the current voice server; audio
//! from an SSRC without one is held briefly instead of being guessed.

use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};

/// Audio held for an SSRC whose owner is not known yet: the first words
/// of someone whose announcement (op 5) comes a moment after their audio.
const HOLD_FOR: Duration = Duration::from_secs(2);
/// 20 ms packets held per SSRC at most: [`HOLD_FOR`] of audio.
const HOLD_PACKETS: usize = 100;
/// Announcements that came this long before a server change belong to the
/// new connection: songbird starts its websocket before it reports the
/// connection, so the new server's replay can arrive first.
const REPLAY_GRACE: Duration = Duration::from_secs(3);

struct Mapping {
    user: u64,
    at: Instant,
    /// Learned on a previous voice server, whose SSRCs mean nothing now.
    stale: bool,
}

/// SSRC to user for one room.
#[derive(Default)]
pub(super) struct Ssrcs {
    map: HashMap<u32, Mapping>,
    held: HashMap<u32, VecDeque<(Instant, Vec<i16>)>>,
    server: Option<String>,
}

impl Ssrcs {
    /// Discord announced `ssrc` as `user`. A user sends voice on one SSRC,
    /// so their older ones are dropped. Returns the other user the SSRC
    /// belonged to before, if any.
    pub fn map(&mut self, ssrc: u32, user: u64, now: Instant) -> Option<u64> {
        self.map.retain(|s, m| *s == ssrc || m.user != user);
        let fresh = Mapping {
            user,
            at: now,
            stale: false,
        };
        self.map
            .insert(ssrc, fresh)
            .map(|old| old.user)
            .filter(|old| *old != user)
    }

    /// The user behind `ssrc`, only from an announcement on this server.
    pub fn user_of(&self, ssrc: u32) -> Option<u64> {
        self.map.get(&ssrc).filter(|m| !m.stale).map(|m| m.user)
    }

    /// The voice connection came up on `server`. A different server assigns
    /// SSRCs anew, so earlier mappings stop counting until Discord announces
    /// them again; a resumed connection on the same server keeps them.
    pub fn connected(&mut self, server: &str, now: Instant) {
        let moved = self.server.as_deref().is_some_and(|old| old != server);
        self.server = Some(server.to_owned());
        if !moved {
            return;
        }
        let mut staled = 0;
        for mapping in self.map.values_mut() {
            if now.saturating_duration_since(mapping.at) > REPLAY_GRACE {
                mapping.stale = true;
                staled += 1;
            }
        }
        self.held.clear();
        tracing::info!(
            staled,
            "voice server changed; waiting for speakers to be announced again"
        );
    }

    /// Keeps a packet from an SSRC without a fresh mapping.
    pub fn hold(&mut self, ssrc: u32, pcm: &[i16], now: Instant) {
        let held = self.held.entry(ssrc).or_default();
        if held.len() == HOLD_PACKETS {
            held.pop_front();
        }
        held.push_back((now, pcm.to_vec()));
    }

    /// The packets held for `ssrc` that are recent enough to belong to
    /// what its owner is saying now, oldest first.
    pub fn release(&mut self, ssrc: u32, now: Instant) -> Vec<Vec<i16>> {
        let Some(held) = self.held.remove(&ssrc) else {
            return Vec::new();
        };
        held.into_iter()
            .filter(|(at, _)| now.saturating_duration_since(*at) <= HOLD_FOR)
            .map(|(_, pcm)| pcm)
            .collect()
    }

    /// Forgets a user who left.
    pub fn forget(&mut self, user: u64) {
        let gone: Vec<u32> = self
            .map
            .iter()
            .filter(|(_, m)| m.user == user)
            .map(|(ssrc, _)| *ssrc)
            .collect();
        for ssrc in gone {
            self.map.remove(&ssrc);
            self.held.remove(&ssrc);
        }
    }

    /// Forgets everyone.
    pub fn clear(&mut self) {
        self.map.clear();
        self.held.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::{HOLD_FOR, REPLAY_GRACE, Ssrcs};
    use std::time::{Duration, Instant};

    /// A new voice server reuses SSRC numbers: one that was Alice's must
    /// not put Bob's voice in her name before Discord says whose it is.
    #[test]
    fn a_server_change_stops_old_mappings_until_announced_again() {
        let start = Instant::now();
        let mut ssrcs = Ssrcs::default();
        ssrcs.connected("eu-1", start);
        ssrcs.map(10, 1, start);
        let later = start + REPLAY_GRACE + Duration::from_secs(1);
        ssrcs.connected("eu-1", later);
        assert_eq!(ssrcs.user_of(10), Some(1), "a resume keeps mappings");
        ssrcs.connected("eu-2", later);
        assert_eq!(ssrcs.user_of(10), None, "never guessed after a move");
        ssrcs.hold(10, &[7; 4], later);
        assert_eq!(ssrcs.map(10, 2, later), Some(1));
        assert_eq!(ssrcs.user_of(10), Some(2));
        assert_eq!(ssrcs.release(10, later), vec![vec![7; 4]]);
    }

    #[test]
    fn a_user_keeps_one_ssrc_and_old_held_audio_is_dropped() {
        let now = Instant::now();
        let mut ssrcs = Ssrcs::default();
        ssrcs.map(10, 1, now);
        ssrcs.map(11, 1, now);
        assert_eq!(ssrcs.user_of(10), None);
        assert_eq!(ssrcs.user_of(11), Some(1));
        ssrcs.hold(12, &[1], now);
        ssrcs.hold(12, &[2], now + HOLD_FOR);
        let released = ssrcs.release(12, now + HOLD_FOR + Duration::from_millis(1));
        assert_eq!(released, vec![vec![2]]);
        ssrcs.forget(1);
        assert_eq!(ssrcs.user_of(11), None);
    }
}
