//! `sintra-speech probe`: a minimal client that streams a WAV file to a
//! running server in real time and prints what comes back.

use anyhow::{Context, bail};
use sintra_shared::Locale;
use sintra_speech_protocol::{
    CoreToSpeech, Endpoint, FRAME_SAMPLES, ListenOptions, PROTOCOL_VERSION, SpeechToCore,
    read_frame, write_frame,
};
use std::path::Path;
use std::time::{Duration, Instant};

/// Streams `wav` as stream 1 and optionally asks for `say` to be spoken,
/// in the named voice if one is given.
pub fn run(
    endpoint: Endpoint,
    locale: Option<Locale>,
    say: Option<(String, Option<String>)>,
    wav: &Path,
) -> anyhow::Result<()> {
    let pcm = super::bench::read_16k(wav)?;
    super::runtime()?.block_on(async move {
        let (mut reader, mut writer) = endpoint
            .connect()
            .await
            .with_context(|| format!("cannot connect to {endpoint}"))?;
        let hello = CoreToSpeech::Hello {
            version: PROTOCOL_VERSION,
            client: concat!("sintra-speech-probe/", env!("CARGO_PKG_VERSION")).into(),
        };
        write_frame(&mut writer, &hello).await?;
        match read_frame::<_, SpeechToCore>(&mut reader).await? {
            Some(ready @ SpeechToCore::Ready { .. }) => println!("{ready:?}"),
            other => bail!("unexpected answer to Hello: {other:?}"),
        }
        let started = Instant::now();
        let sender = tokio::spawn(async move {
            let listen = ListenOptions {
                wake_word: false,
                transcribe: true,
            };
            write_frame(
                &mut writer,
                &CoreToSpeech::Open {
                    stream: 1,
                    locale,
                    listen,
                },
            )
            .await?;
            let silence = vec![0i16; FRAME_SAMPLES * 75];
            let mut tick = tokio::time::interval(Duration::from_millis(20));
            for frame in pcm
                .chunks(FRAME_SAMPLES)
                .chain(silence.chunks(FRAME_SAMPLES))
            {
                tick.tick().await;
                let audio = CoreToSpeech::Audio {
                    stream: 1,
                    pcm: frame.to_vec(),
                };
                write_frame(&mut writer, &audio).await?;
            }
            write_frame(&mut writer, &CoreToSpeech::Close { stream: 1 }).await?;
            if let Some((text, voice)) = say {
                let locale = locale.unwrap_or(Locale::detect(&text));
                write_frame(
                    &mut writer,
                    &CoreToSpeech::Synthesize {
                        id: 1,
                        locale,
                        text,
                        voice,
                        speed: None,
                    },
                )
                .await?;
            }
            write_frame(&mut writer, &CoreToSpeech::Health).await?;
            // Keep the writer open until the reader has seen the answers.
            tokio::time::sleep(Duration::from_secs(30)).await;
            anyhow::Ok(())
        });
        let mut speech_samples = 0usize;
        loop {
            let next = tokio::time::timeout(
                Duration::from_secs(5),
                read_frame::<_, SpeechToCore>(&mut reader),
            );
            let Ok(message) = next.await else { break };
            let at = started.elapsed().as_millis();
            match message? {
                Some(SpeechToCore::Speech {
                    pcm,
                    sample_rate,
                    last,
                    ..
                }) => {
                    speech_samples += pcm.len();
                    if last {
                        println!(
                            "{at:>6} ms  speech done: {speech_samples} samples at {sample_rate} Hz"
                        );
                    }
                }
                Some(other) => println!("{at:>6} ms  {other:?}"),
                None => break,
            }
        }
        sender.abort();
        Ok(())
    })
}
