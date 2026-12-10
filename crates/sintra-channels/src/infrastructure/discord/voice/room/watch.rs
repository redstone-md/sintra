//! What a room heard, for a periodic summary at INFO, and the detection of
//! speakers Discord announced whose audio songbird never decrypted.
//!
//! Songbird drops DAVE-encrypted packets silently while the session or a
//! user's decryptor is not ready, so the only trace of that failure is an
//! announced speaker (voice gateway op 5) whose SSRC never shows up with
//! decoded audio.

use sintra_voice::SpeechLink;
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

/// How often a room checks its counters.
pub(super) const CHECK: Duration = Duration::from_secs(5);
/// Checks between two summaries: one every 30 s at most.
const SUMMARY_EVERY: u32 = 6;
/// How long an announced speaker may stay without decoded audio.
const SILENT_AFTER: Duration = Duration::from_secs(10);
/// Unmapped packets of one SSRC before a warning: an announcement may
/// trail the first packets by a few ticks.
const UNMAPPED_WARN: u32 = 50;
/// Announcements this soon after a connection are not watched: Discord
/// replays them for everyone present, talking or not.
const CONNECT_GRACE: Duration = Duration::from_secs(5);
/// Least time between two forced reconnects of the voice connection.
const RECONNECT_GAP: Duration = Duration::from_secs(120);

/// What a final transcript led to, for the counters.
#[derive(Debug, Clone, Copy)]
pub(super) enum Outcome {
    Ignore,
    Listen,
    Fast,
    Agent,
}

/// Counters of one summary window.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Counts {
    /// 20 ms packets with decoded audio.
    pub voice: u64,
    /// Packets songbird could not decode.
    pub undecoded: u64,
    /// Packets from an SSRC no op 5 mapped to a user.
    pub unmapped: u64,
    /// Speakers given an engine stream, and speakers `acl.toml` does not list.
    pub admitted: u32,
    pub ignored: u32,
    /// 16 kHz frames sent to the engine, and frames it could not take.
    pub frames: u64,
    pub dropped: u64,
    /// Final transcripts, and what they led to.
    pub transcripts: u32,
    pub ignore: u32,
    pub listen: u32,
    pub fast: u32,
    pub agent: u32,
}

/// One room's observations.
#[derive(Default)]
pub(super) struct Watch {
    pub counts: Counts,
    /// SSRCs announced speaking, waiting for their first decoded packet.
    announced: HashMap<u32, Instant>,
    heard: HashSet<u32>,
    unmapped_seen: HashMap<u32, u32>,
    link: Option<SpeechLink>,
    last_transcript: Option<Instant>,
    last_reconnect: Option<Instant>,
    /// Whether any audio decoded since the last forced reconnect; another
    /// reconnect that did not help is not tried.
    fresh_audio: bool,
    watch_from: Option<Instant>,
    checks: u32,
}

impl Watch {
    /// The voice connection came up at `now`; announcements around it are
    /// not watched.
    pub fn connected(&mut self, now: Instant) {
        self.watch_from = Some(now + CONNECT_GRACE);
        self.announced.clear();
    }

    /// Discord announced `ssrc` speaking.
    pub fn announced(&mut self, ssrc: u32, now: Instant) {
        let early = self.watch_from.is_some_and(|from| now < from);
        if !early && !self.heard.contains(&ssrc) {
            self.announced.entry(ssrc).or_insert(now);
        }
    }

    /// A packet of `ssrc` was decoded.
    pub fn decoded(&mut self, ssrc: u32) {
        self.counts.voice += 1;
        self.fresh_audio = true;
        if self.heard.insert(ssrc) {
            self.announced.remove(&ssrc);
        }
    }

    /// A decoded packet came from an SSRC without a user; true once per
    /// SSRC, after [`UNMAPPED_WARN`] packets, so the caller warns once.
    pub fn unmapped(&mut self, ssrc: u32) -> bool {
        self.counts.unmapped += 1;
        let seen = self.unmapped_seen.entry(ssrc).or_default();
        *seen += 1;
        *seen == UNMAPPED_WARN
    }

    /// A final transcript and its outcome.
    pub fn transcript(&mut self, outcome: Outcome, now: Instant) {
        self.last_transcript = Some(now);
        let c = &mut self.counts;
        c.transcripts += 1;
        *match outcome {
            Outcome::Ignore => &mut c.ignore,
            Outcome::Listen => &mut c.listen,
            Outcome::Fast => &mut c.fast,
            Outcome::Agent => &mut c.agent,
        } += 1;
    }

    /// Announced SSRCs still without audio after [`SILENT_AFTER`]. Each is
    /// reported once; a new announcement can report it again.
    pub fn silent(&mut self, now: Instant) -> Vec<u32> {
        let silent: Vec<u32> = self
            .announced
            .iter()
            .filter(|(_, at)| now.duration_since(**at) >= SILENT_AFTER)
            .map(|(ssrc, _)| *ssrc)
            .collect();
        for ssrc in &silent {
            self.announced.remove(ssrc);
        }
        silent
    }

    /// Whether a forced reconnect may run now: not within
    /// [`RECONNECT_GAP`] of the last one, nor after one that brought no
    /// audio. Records it if so.
    pub fn may_reconnect(&mut self, now: Instant) -> bool {
        let tried = self.last_reconnect.is_some();
        let recent = self
            .last_reconnect
            .is_some_and(|at| now.duration_since(at) < RECONNECT_GAP);
        if recent || (tried && !self.fresh_audio) {
            return false;
        }
        self.last_reconnect = Some(now);
        self.fresh_audio = false;
        self.connected(now);
        true
    }

    /// The counters of the window and the engine link, every
    /// [`SUMMARY_EVERY`] checks and only when something happened or the
    /// link changed. Starts a new window.
    pub fn summary(&mut self, link: SpeechLink) -> Option<(Counts, SpeechLink)> {
        self.checks += 1;
        if self.checks < SUMMARY_EVERY {
            return None;
        }
        self.checks = 0;
        let changed = self.link.replace(link) != Some(link);
        let counts = std::mem::take(&mut self.counts);
        (changed || counts != Counts::default()).then_some((counts, link))
    }

    /// Seconds since the last final transcript.
    pub fn transcript_age(&self, now: Instant) -> Option<u64> {
        self.last_transcript
            .map(|at| now.duration_since(at).as_secs())
    }
}

#[cfg(test)]
mod tests {
    use super::{RECONNECT_GAP, SILENT_AFTER, SUMMARY_EVERY, UNMAPPED_WARN, Watch};
    use sintra_voice::SpeechLink;

    #[test]
    fn an_announced_speaker_without_audio_is_reported_once() {
        let now = std::time::Instant::now();
        let mut watch = Watch::default();
        watch.announced(7, now);
        watch.announced(8, now);
        watch.decoded(8);
        assert!(watch.silent(now).is_empty());
        assert_eq!(watch.silent(now + SILENT_AFTER), vec![7]);
        assert!(watch.silent(now + SILENT_AFTER * 2).is_empty());
        // Once heard, an SSRC is never reported again.
        watch.announced(8, now);
        assert!(watch.silent(now + SILENT_AFTER).is_empty());
        assert!(watch.may_reconnect(now));
        assert!(!watch.may_reconnect(now + RECONNECT_GAP), "it did not help");
        watch.decoded(9);
        assert!(!watch.may_reconnect(now + SILENT_AFTER));
        assert!(watch.may_reconnect(now + RECONNECT_GAP));
        // Announcements replayed right after a connection are not watched.
        watch.announced(10, now + RECONNECT_GAP);
        assert!(watch.silent(now + RECONNECT_GAP * 2).is_empty());
    }

    #[test]
    fn summaries_come_only_when_something_changed() {
        let mut watch = Watch::default();
        let next = |watch: &mut Watch| {
            (1..SUMMARY_EVERY)
                .for_each(|_| assert!(watch.summary(SpeechLink::Connected).is_none()));
            watch.summary(SpeechLink::Connected)
        };
        assert!(next(&mut watch).is_some(), "the first one shows the link");
        assert!(next(&mut watch).is_none());
        let warned = (0..UNMAPPED_WARN * 2).filter(|_| watch.unmapped(3)).count();
        assert_eq!(warned, 1);
        let (counts, _) = next(&mut watch).unwrap();
        assert_eq!(counts.unmapped, u64::from(UNMAPPED_WARN * 2));
        assert!(next(&mut watch).is_none());
    }
}
