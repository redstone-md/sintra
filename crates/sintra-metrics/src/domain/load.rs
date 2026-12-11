//! Machine and process load at one moment, and the port that reads it.

/// Load of a group of processes, such as the core, the speech engine or
/// the ffmpeg decoders the core started.
#[derive(Debug, Clone, PartialEq)]
pub struct GroupLoad {
    /// Group name: `sintra`, `sintra-speech`, `ffmpeg`, `yt-dlp`,
    /// `browser`, `mcp` or `other`.
    pub group: &'static str,
    /// CPU in percent of the whole machine (all cores).
    pub cpu: f64,
    /// Resident memory in bytes.
    pub rss: f64,
    /// Processes in the group.
    pub processes: f64,
    /// Threads in the group.
    pub threads: f64,
}

/// One reading.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LoadSample {
    /// CPU of the machine in percent.
    pub cpu: f64,
    /// Used and total memory in bytes.
    pub memory_used: f64,
    /// Total memory in bytes.
    pub memory_total: f64,
    /// One- and five-minute load averages, where the OS has them.
    pub load: Option<(f64, f64)>,
    /// Logical CPUs.
    pub cores: f64,
    /// The groups seen in this reading.
    pub groups: Vec<GroupLoad>,
}

/// Reads machine and process load.
pub trait LoadSource: Send {
    /// Takes a reading; called once a second.
    fn sample(&mut self) -> LoadSample;
}
