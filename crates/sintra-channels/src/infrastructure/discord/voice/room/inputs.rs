//! Songbird inputs for music tracks and synthesized speech.

use super::pipe::FfmpegYtDlp;
use super::replay::LocalFile;
use sintra_media::{SourceKind, Track};
use sintra_voice::application::audio::{resample, to_f32};
use songbird::input::codecs::{get_codec_registry, get_probe};
use songbird::input::{HttpRequest, Input, RawAdapter};
use std::io::Cursor;
use std::time::Duration;

/// A lazy input for a track: radio streams are fetched directly, everything
/// else goes through yt-dlp and ffmpeg when playback starts, `start` into it.
fn music(
    track: &Track,
    client: reqwest_serenity::Client,
    ytdlp: &'static str,
    start: Duration,
) -> Input {
    match track.source {
        SourceKind::Radio => HttpRequest::new(client, track.locator.clone()).into(),
        // Recordings played back; a file on this machine needs no yt-dlp.
        SourceKind::Local => Input::Lazy(Box::new(LocalFile::new(&track.locator, start))),
        _ => Input::Lazy(Box::new(FfmpegYtDlp::new(
            ytdlp,
            client,
            track.locator.clone(),
            start,
        ))),
    }
}

/// Longest wait for a radio stream to answer and show its format.
const PROBE_TIMEOUT: Duration = Duration::from_secs(6);

/// The first candidate that plays, already opened: radio stations are
/// probed in order, because directory entries are often dead or refuse
/// connections. yt-dlp tracks open lazily; yt-dlp itself was just run by
/// the search, so they rarely fail here.
pub(super) async fn first_playable(
    candidates: Vec<Track>,
    client: reqwest_serenity::Client,
    ytdlp: &'static str,
    start: Duration,
) -> Option<(Track, Input)> {
    for track in candidates {
        // songbird passes the locator to yt-dlp without "--"; a leading dash
        // would be read as an option.
        if track.locator.starts_with('-') {
            tracing::warn!("skipping a track whose locator looks like an option");
            continue;
        }
        let input = music(&track, client.clone(), ytdlp, start);
        if !track.live {
            return Some((track, input));
        }
        let opened = tokio::time::timeout(
            PROBE_TIMEOUT,
            input.make_playable_async(get_codec_registry(), get_probe()),
        )
        .await;
        match opened {
            Ok(Ok(input)) => return Some((track, input)),
            Ok(Err(error)) => tracing::info!(%error, "radio station did not play; trying the next"),
            Err(_) => tracing::info!("radio station timed out; trying the next"),
        }
    }
    None
}

/// Longest wait for a track's metadata, which runs `yt-dlp -j` for lazy inputs.
const METADATA_TIMEOUT: Duration = Duration::from_secs(15);

/// When to start loading the next queued track: five seconds before this one
/// ends, as songbird's own `enqueue` does. Fetched here, bounded, so the
/// caller never holds the call lock across a yt-dlp run.
pub(super) async fn preload_time(input: &mut Input) -> Option<Duration> {
    let Input::Lazy(compose) = input else {
        return None;
    };
    tokio::time::timeout(METADATA_TIMEOUT, compose.aux_metadata())
        .await
        .ok()?
        .ok()?
        .duration
        .map(|d| d.saturating_sub(Duration::from_secs(5)))
}

/// Rate songbird mixes at. Speech is handed over at this rate because
/// songbird's resampler panics (and `panic = "abort"` takes the process
/// down) when an input rate needs more frames per chunk than its 960-frame
/// scratch buffer, which odd rates such as pitch-shifted clips do.
const MIX_RATE: u32 = 48_000;

/// An input for mono speech at the voice's `rate` (22 050 Hz for Piper
/// medium voices), resampled here to the mixer's rate.
pub(super) fn speech(pcm: &[i16], rate: u32) -> Input {
    let mono = to_f32(pcm);
    let mono = if rate == MIX_RATE || rate == 0 {
        mono
    } else {
        resample(&mono, rate, MIX_RATE).unwrap_or_else(|error| {
            tracing::warn!(%error, rate, "cannot resample speech, dropping the clip");
            Vec::new()
        })
    };
    let bytes: Vec<u8> = mono.iter().flat_map(|s| s.to_le_bytes()).collect();
    RawAdapter::new(Cursor::new(bytes), MIX_RATE, 1).into()
}

#[cfg(test)]
mod tests {
    use super::speech;
    use songbird::input::codecs::{get_codec_registry, get_probe};

    /// Guards the `pcm` codec feature (without it speech plays as nothing)
    /// and the crash a pitch-shifted clip at an odd rate caused in songbird's
    /// resampler: speech reaches songbird at the mixer's rate.
    #[tokio::test]
    async fn speech_at_an_odd_rate_decodes_at_the_mixer_rate() {
        let pcm: Vec<i16> = (0..3200).map(|n| ((n % 40) * 300) as i16).collect();
        let mut input = speech(&pcm, 24_028)
            .make_playable_async(get_codec_registry(), get_probe())
            .await
            .expect("raw speech must decode");
        let parsed = input.parsed_mut().expect("parsed");
        let params = parsed
            .format
            .default_track()
            .expect("a track")
            .codec_params
            .clone();
        assert_eq!(params.sample_rate, Some(48_000));
        assert_eq!(params.channels.map(|c| c.count()), Some(1));
        let mut frames = 0;
        while let Ok(packet) = parsed.format.next_packet() {
            frames += parsed.decoder.decode(&packet).expect("decodes").frames();
        }
        assert_eq!(frames, 3200 * 48_000 / 24_028);
    }
}
