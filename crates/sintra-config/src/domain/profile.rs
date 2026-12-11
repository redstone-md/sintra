//! Hardware profiles that size local speech to the machine.

use crate::domain::host::Host;
use serde::{Deserialize, Serialize};

/// Target hardware. Raspberry Pi 4 with 4 GB is the reference target; the
/// default is `auto`, so a desktop or server gets the accurate models and
/// the second pass without a setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Profile {
    /// Raspberry Pi 4, 4 GB: 4 Cortex-A72 cores.
    Pi4,
    /// Raspberry Pi 5: 4 Cortex-A76 cores.
    Pi5,
    /// A desktop or laptop CPU with 4-8 cores and 8 GB or more.
    Desktop,
    /// A many-core server with 16 GB or more: accurate models, many speakers.
    Server,
    /// Pick one of the others from the cores, memory and board at start.
    #[default]
    Auto,
}

impl Profile {
    /// The profiles a person can choose, `auto` last.
    pub const ALL: [Self; 5] = [
        Self::Pi4,
        Self::Pi5,
        Self::Desktop,
        Self::Server,
        Self::Auto,
    ];

    /// Replaces `auto` with the profile detected for this machine.
    pub fn resolve(self) -> Self {
        match self {
            Self::Auto => Self::detect(&Host::current()),
            other => other,
        }
    }

    /// The profile for a machine. Raspberry Pi boards are named by their
    /// device tree; otherwise cores and memory decide, and anything small
    /// falls back to `pi4`, whose models run everywhere.
    pub fn detect(host: &Host) -> Self {
        let board = host.board.as_deref().unwrap_or_default();
        if board.contains("Raspberry Pi 5") {
            return Self::Pi5;
        }
        if board.contains("Raspberry Pi") {
            return Self::Pi4;
        }
        // 16 GB machines report about 15.5 GB of usable memory.
        if host.cores >= 8 && host.memory_mb >= 15_000 {
            Self::Server
        } else if host.cores >= 4 && host.memory_mb >= 7_000 {
            Self::Desktop
        } else {
            Self::Pi4
        }
    }

    /// Speakers transcribed locally at once; more go to a cloud STT or wait.
    pub fn max_local_stt_streams(self) -> usize {
        match self {
            Self::Pi4 | Self::Auto => 2,
            Self::Pi5 => 4,
            Self::Desktop => 8,
            Self::Server => 16,
        }
    }

    /// ONNX threads per streaming recognizer and per second-pass decode. One
    /// per stream keeps cores free for other speakers: VAD gates decoding to
    /// the moments someone speaks.
    pub fn stt_threads(self) -> usize {
        match self {
            Self::Pi4 | Self::Pi5 | Self::Auto => 1,
            Self::Desktop | Self::Server => 2,
        }
    }

    /// Threads for TTS. On a Pi 4, 2 threads give Piper an RTF of about 0.48
    /// and leave cores for recognition and music. Supertonic gains nothing
    /// past 4: on a 4-core x86 host 2 threads were faster than 4.
    pub fn tts_threads(self) -> usize {
        match self {
            Self::Pi4 | Self::Auto => 2,
            Self::Pi5 => 3,
            Self::Desktop | Self::Server => 4,
        }
    }

    /// Memory for loaded voices, in MB. A medium Piper voice takes about
    /// 95 MB, so a Pi 4 with 4 GB keeps three beside the recognizers; a
    /// server keeps every installed voice.
    pub fn tts_memory_mb(self) -> u32 {
        match self {
            Self::Pi4 | Self::Auto => 300,
            Self::Pi5 => 600,
            Self::Desktop => 1500,
            Self::Server => 4000,
        }
    }

    /// Whether the final transcript is decoded again by an offline model
    /// when `speech.second_pass` is unset. It adds 0.1-0.3 s after the end
    /// of speech on a desktop CPU and 300-800 MB, too much for a Pi.
    pub fn second_pass(self) -> bool {
        matches!(self, Self::Desktop | Self::Server)
    }

    /// Whether the default models are the larger, more accurate ones.
    pub fn accurate_models(self) -> bool {
        matches!(self, Self::Server)
    }
}

#[cfg(test)]
mod tests {
    use super::Profile;
    use crate::domain::host::Host;

    fn host(arch: &str, cores: usize, memory_gb: u64, board: Option<&str>) -> Host {
        Host {
            arch: arch.into(),
            cores,
            memory_mb: memory_gb * 1024 - 600,
            board: board.map(Into::into),
        }
    }

    #[test]
    fn auto_picks_the_profile_from_board_cores_and_memory() {
        let pi5 = host("aarch64", 4, 8, Some("Raspberry Pi 5 Model B Rev 1.0"));
        assert_eq!(Profile::detect(&pi5), Profile::Pi5);
        let pi4 = host("aarch64", 4, 8, Some("Raspberry Pi 4 Model B Rev 1.4"));
        assert_eq!(Profile::detect(&pi4), Profile::Pi4);
        // A Ryzen 5 3600X: 12 hardware threads, 32 GB.
        assert_eq!(
            Profile::detect(&host("x86_64", 12, 32, None)),
            Profile::Server
        );
        assert_eq!(
            Profile::detect(&host("x86_64", 4, 16, None)),
            Profile::Desktop
        );
        assert_eq!(
            Profile::detect(&host("aarch64", 8, 16, None)),
            Profile::Server
        );
        assert_eq!(Profile::detect(&host("x86_64", 2, 4, None)), Profile::Pi4);
    }

    #[test]
    fn every_profile_parses_in_kebab_case() {
        for (text, profile) in ["pi4", "pi5", "desktop", "server", "auto"]
            .iter()
            .zip(Profile::ALL)
        {
            let parsed: Profile = serde_json::from_str(&format!("\"{text}\"")).unwrap();
            assert_eq!(parsed, profile);
        }
    }
}
