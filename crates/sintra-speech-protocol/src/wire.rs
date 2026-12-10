//! Framing on the socket: each message is a 4-byte little-endian length
//! followed by that many bytes of JSON.
//!
//! JSON keeps the protocol readable with `socat` and needs no schema tool; a
//! 20 ms frame is about 2 KB, which a Unix socket carries in microseconds.

use serde::Serialize;
use serde::de::DeserializeOwned;

/// Largest accepted message body. Ten seconds of synthesized speech in one
/// chunk is about 1 MB of JSON; anything larger is a broken peer.
pub const MAX_FRAME: usize = 4 * 1024 * 1024;

/// Length of the prefix before each body.
pub const HEADER_LEN: usize = 4;

/// Why a frame could not be built or read.
#[derive(Debug)]
pub enum WireError {
    /// The body is larger than [`MAX_FRAME`].
    TooLarge(usize),
    /// The body is not a valid message.
    Malformed(serde_json::Error),
}

impl std::fmt::Display for WireError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooLarge(len) => write!(f, "speech frame of {len} bytes is too large"),
            Self::Malformed(error) => write!(f, "malformed speech frame: {error}"),
        }
    }
}

impl std::error::Error for WireError {}

/// Encodes one message with its length prefix.
pub fn encode<T: Serialize>(message: &T) -> Result<Vec<u8>, WireError> {
    let body = serde_json::to_vec(message).map_err(WireError::Malformed)?;
    if body.len() > MAX_FRAME {
        return Err(WireError::TooLarge(body.len()));
    }
    let mut frame = Vec::with_capacity(HEADER_LEN + body.len());
    frame.extend_from_slice(&(body.len() as u32).to_le_bytes());
    frame.extend_from_slice(&body);
    Ok(frame)
}

/// Reads the body length from a header, refusing oversized frames before
/// any body is buffered.
pub fn body_len(header: [u8; HEADER_LEN]) -> Result<usize, WireError> {
    let len = u32::from_le_bytes(header) as usize;
    if len > MAX_FRAME {
        return Err(WireError::TooLarge(len));
    }
    Ok(len)
}

/// Decodes one body read after its header.
pub fn decode<T: DeserializeOwned>(body: &[u8]) -> Result<T, WireError> {
    serde_json::from_slice(body).map_err(WireError::Malformed)
}

#[cfg(test)]
mod tests {
    use super::{HEADER_LEN, body_len, decode, encode};
    use crate::CoreToSpeech;

    #[test]
    fn a_frame_round_trips_and_oversized_headers_are_refused() {
        let message = CoreToSpeech::Audio {
            stream: 7,
            pcm: vec![0, -1, i16::MAX, i16::MIN],
        };
        let frame = encode(&message).unwrap();
        let header: [u8; HEADER_LEN] = frame[..HEADER_LEN].try_into().unwrap();
        let len = body_len(header).unwrap();
        assert_eq!(len, frame.len() - HEADER_LEN);
        let back: CoreToSpeech = decode(&frame[HEADER_LEN..]).unwrap();
        assert_eq!(back, message);
        assert!(body_len(u32::MAX.to_le_bytes()).is_err());
    }
}
