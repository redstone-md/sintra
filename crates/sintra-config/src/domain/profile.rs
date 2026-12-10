//! Hardware profiles that size local speech to the board.

use serde::{Deserialize, Serialize};

/// Target hardware. Raspberry Pi 4 with 4 GB is the reference target.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Profile {
    /// Raspberry Pi 4, 4 GB: 4 Cortex-A72 cores.
    #[default]
    Pi4,
    /// Raspberry Pi 5: 4 Cortex-A76 cores.
    Pi5,
    /// A desktop or server CPU.
    Desktop,
}

impl Profile {
    /// Speakers transcribed locally at once; more go to a cloud STT or wait.
    pub fn max_local_stt_streams(self) -> usize {
        match self {
            Self::Pi4 => 2,
            Self::Pi5 => 4,
            Self::Desktop => 8,
        }
    }

    /// ONNX threads per streaming recognizer. One per stream keeps cores free
    /// for other speakers: VAD gates decoding to the moments someone speaks.
    pub fn stt_threads(self) -> usize {
        match self {
            Self::Pi4 | Self::Pi5 => 1,
            Self::Desktop => 2,
        }
    }

    /// Threads for Piper TTS. On a Pi 4, 2 threads give RTF about 0.48 and leave
    /// cores for recognition and music.
    pub fn tts_threads(self) -> usize {
        match self {
            Self::Pi4 => 2,
            Self::Pi5 => 3,
            Self::Desktop => 4,
        }
    }

    /// Memory for loaded voices, in MB. A medium Piper voice takes about
    /// 95 MB, so a Pi 4 with 4 GB keeps three beside the recognizers.
    pub fn tts_memory_mb(self) -> u32 {
        match self {
            Self::Pi4 => 300,
            Self::Pi5 => 600,
            Self::Desktop => 1200,
        }
    }
}
