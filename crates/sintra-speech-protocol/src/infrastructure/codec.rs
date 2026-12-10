//! Length-prefixed frames carrying `postcard`-encoded messages.

use serde::Serialize;
use serde::de::DeserializeOwned;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

/// Largest accepted frame. One second of 48 kHz PCM is 96 KB, so 1 MiB leaves
/// room while stopping a corrupt length from allocating gigabytes.
pub const MAX_FRAME_BYTES: usize = 1 << 20;

/// Why a frame could not be read or written.
#[derive(Debug, thiserror::Error)]
pub enum FrameError {
    /// The socket failed or closed in the middle of a frame.
    #[error("socket error: {0}")]
    Io(#[from] std::io::Error),
    /// The length prefix is above [`MAX_FRAME_BYTES`].
    #[error("frame of {0} bytes is over the limit")]
    TooLarge(usize),
    /// The payload is not a valid message.
    #[error("cannot decode message: {0}")]
    Decode(postcard::Error),
    /// The message cannot be encoded.
    #[error("cannot encode message: {0}")]
    Encode(postcard::Error),
}

/// Writes one message as a frame and flushes it.
pub async fn write_frame<W, T>(writer: &mut W, message: &T) -> Result<(), FrameError>
where
    W: AsyncWrite + Unpin + ?Sized,
    T: Serialize,
{
    let payload = postcard::to_stdvec(message).map_err(FrameError::Encode)?;
    if payload.len() > MAX_FRAME_BYTES {
        return Err(FrameError::TooLarge(payload.len()));
    }
    // One buffer and one write: small audio frames are not split into two
    // syscalls or two TCP segments.
    let mut frame = Vec::with_capacity(4 + payload.len());
    frame.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    frame.extend_from_slice(&payload);
    writer.write_all(&frame).await?;
    writer.flush().await?;
    Ok(())
}

/// Reads one frame. Returns `None` when the peer closed the connection cleanly
/// between frames.
pub async fn read_frame<R, T>(reader: &mut R) -> Result<Option<T>, FrameError>
where
    R: AsyncRead + Unpin + ?Sized,
    T: DeserializeOwned,
{
    let mut prefix = [0u8; 4];
    match reader.read_exact(&mut prefix).await {
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(None),
        Err(e) => return Err(e.into()),
    }
    let len = u32::from_be_bytes(prefix) as usize;
    if len > MAX_FRAME_BYTES {
        return Err(FrameError::TooLarge(len));
    }
    let mut payload = vec![0u8; len];
    reader.read_exact(&mut payload).await?;
    postcard::from_bytes(&payload)
        .map(Some)
        .map_err(FrameError::Decode)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CoreToSpeech, SpeechToCore, TranscriptInfo};
    use sintra_shared::Locale;

    #[tokio::test]
    async fn messages_survive_a_round_trip_and_eof_is_clean() {
        let (mut a, mut b) = tokio::io::duplex(4096);
        let audio = CoreToSpeech::Audio {
            stream: 7,
            pcm: (0..320).map(|i| i as i16 - 160).collect(),
        };
        let fin = SpeechToCore::Final {
            stream: 7,
            text: "включи джаз".into(),
            locale: Locale::Ru,
            info: TranscriptInfo {
                start_ms: 10,
                end_ms: 900,
                decode_ms: 40,
                confidence: 0.8,
            },
        };
        let say = CoreToSpeech::Synthesize {
            id: 3,
            locale: Locale::Ru,
            text: "Привет".into(),
            voice: Some("piper-ru-irina".into()),
            speed: Some(1.25),
        };
        write_frame(&mut a, &audio).await.unwrap();
        write_frame(&mut a, &say).await.unwrap();
        write_frame(&mut a, &fin).await.unwrap();
        drop(a);
        assert_eq!(
            read_frame::<_, CoreToSpeech>(&mut b).await.unwrap(),
            Some(audio)
        );
        assert_eq!(
            read_frame::<_, CoreToSpeech>(&mut b).await.unwrap(),
            Some(say)
        );
        assert_eq!(
            read_frame::<_, SpeechToCore>(&mut b).await.unwrap(),
            Some(fin)
        );
        assert!(
            read_frame::<_, SpeechToCore>(&mut b)
                .await
                .unwrap()
                .is_none()
        );
    }

    #[tokio::test]
    async fn an_oversized_length_is_refused_before_allocating() {
        let (mut a, mut b) = tokio::io::duplex(64);
        a.write_all(&u32::MAX.to_be_bytes()).await.unwrap();
        let err = read_frame::<_, CoreToSpeech>(&mut b).await.unwrap_err();
        assert!(matches!(err, FrameError::TooLarge(_)));
    }
}
