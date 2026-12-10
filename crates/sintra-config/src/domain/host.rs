//! What `profile = "auto"` looks at: the CPU, the memory and the board.

/// The facts about a machine that choose its profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Host {
    /// CPU architecture, as `std::env::consts::ARCH` names it.
    pub arch: String,
    /// Hardware threads available to the process.
    pub cores: usize,
    /// Total memory in MB; 0 when unknown.
    pub memory_mb: u64,
    /// Board name from the device tree, such as "Raspberry Pi 5 Model B".
    pub board: Option<String>,
}

impl Host {
    /// This machine. Memory and board are read from `/proc` and the device
    /// tree, so outside Linux they are unknown and only cores count.
    pub fn current() -> Self {
        Self {
            arch: std::env::consts::ARCH.into(),
            cores: std::thread::available_parallelism().map_or(1, usize::from),
            memory_mb: std::fs::read_to_string("/proc/meminfo")
                .ok()
                .and_then(|text| mem_total_mb(&text))
                .unwrap_or(0),
            board: std::fs::read_to_string("/proc/device-tree/model")
                .ok()
                .map(|model| model.trim_end_matches('\0').trim().to_string())
                .filter(|model| !model.is_empty()),
        }
    }
}

/// `MemTotal` of a `/proc/meminfo` text, in MB.
fn mem_total_mb(meminfo: &str) -> Option<u64> {
    let line = meminfo.lines().find(|l| l.starts_with("MemTotal:"))?;
    let kb: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kb / 1024)
}
