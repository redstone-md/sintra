//! Songbird inputs for music tracks and synthesized speech.

use super::pipe::FfmpegYtDlp;
use sintra_media::{SourceKind, Track};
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

/// An input for mono speech at the voice's `rate` (22 050 Hz for Piper
/// medium voices); songbird resamples it to 48 kHz.
pub(super) fn speech(pcm: &[i16], rate: u32) -> Input {
    let bytes: Vec<u8> = pcm
        .iter()
        .flat_map(|s| (f32::from(*s) / 32_768.0).to_le_bytes())
        .collect();
    RawAdapter::new(Cursor::new(bytes), rate, 1).into()
}

#[cfg(test)]
mod tests {
    use super::speech;
    use songbird::input::codecs::{get_codec_registry, get_probe};

    /// Guards the `pcm` codec feature: without it speech plays as nothing.
    #[tokio::test]
    async fn synthesized_speech_decodes_at_the_voice_rate() {
        let pcm: Vec<i16> = (0..3200).map(|n| ((n % 40) * 300) as i16).collect();
        let mut input = speech(&pcm, 22_050)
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
        assert_eq!(params.sample_rate, Some(22_050));
        assert_eq!(params.channels.map(|c| c.count()), Some(1));
        let mut frames = 0;
        while let Ok(packet) = parsed.format.next_packet() {
            frames += parsed.decoder.decode(&packet).expect("decodes").frames();
        }
        assert_eq!(frames, 3200);
    }
}
