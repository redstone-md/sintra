//! Load from `sysinfo`: the machine, this process, and the processes it
//! started, grouped by what they are, plus a `sintra-speech` running as its
//! own service.

use crate::domain::load::{GroupLoad, LoadSample, LoadSource};
use std::collections::{BTreeMap, HashMap};
use sysinfo::{Pid, Process, ProcessRefreshKind, ProcessesToUpdate, System};

/// Readings between two scans of every process for new children. Scanning
/// all of `/proc` each second would cost more than the rest together.
const SCAN_EVERY: u32 = 10;
/// Parent links followed when looking for an ancestor.
const MAX_DEPTH: usize = 16;

/// Reads load with `sysinfo`.
pub struct ProcessLoad {
    system: System,
    me: Pid,
    /// Processes watched between scans, with their group.
    watched: Vec<(Pid, &'static str)>,
    readings: u32,
}

impl ProcessLoad {
    /// A probe of this process; `None` where `sysinfo` cannot read the system.
    pub fn new() -> Option<Self> {
        let me = sysinfo::get_current_pid().ok()?;
        let system = System::new().ok()?;
        Some(Self {
            system,
            me,
            watched: Vec::new(),
            readings: 0,
        })
    }

    fn refresh(&mut self) {
        let kind = ProcessRefreshKind::nothing().with_cpu().with_memory();
        if self.readings.is_multiple_of(SCAN_EVERY) {
            self.system
                .refresh_processes_specifics(ProcessesToUpdate::All, true, kind);
            self.watched = self.scan();
        } else {
            let pids: Vec<Pid> = self.watched.iter().map(|(p, _)| *p).collect();
            self.system
                .refresh_processes_specifics(ProcessesToUpdate::Some(&pids), true, kind);
        }
        self.readings = self.readings.wrapping_add(1);
    }

    /// This process, its descendants, and speech engines started elsewhere.
    fn scan(&self) -> Vec<(Pid, &'static str)> {
        let processes = self.system.processes();
        processes
            .iter()
            .filter(|(_, p)| p.thread_kind().is_none())
            .filter_map(|(pid, process)| {
                let name = process.name().to_string_lossy();
                if *pid == self.me {
                    return Some((*pid, "sintra"));
                }
                if descends(processes, process, self.me) {
                    return Some((*pid, group_of(&name)));
                }
                name.starts_with("sintra-speech")
                    .then_some((*pid, "sintra-speech"))
            })
            .collect()
    }
}

impl LoadSource for ProcessLoad {
    fn sample(&mut self) -> LoadSample {
        self.refresh();
        self.system.refresh_cpu_usage();
        self.system.refresh_memory();
        let cores = self.system.cpus().len().max(1) as f64;
        let mut groups: BTreeMap<&'static str, GroupLoad> = BTreeMap::new();
        for (pid, group) in &self.watched {
            let Some(process) = self.system.process(*pid) else {
                continue;
            };
            let load = groups.entry(group).or_insert_with(|| GroupLoad {
                group,
                cpu: 0.0,
                rss: 0.0,
                processes: 0.0,
                threads: 0.0,
            });
            load.cpu += f64::from(process.cpu_usage()) / cores;
            load.rss += process.memory() as f64;
            load.processes += 1.0;
            load.threads += process.tasks().map_or(1, |t| t.len().max(1)) as f64;
        }
        LoadSample {
            cpu: f64::from(self.system.global_cpu_usage()),
            memory_used: self.system.used_memory() as f64,
            memory_total: self.system.total_memory() as f64,
            load: System::load_average().ok().map(|l| (l.one, l.five)),
            cores,
            groups: groups.into_values().collect(),
        }
    }
}

fn descends(processes: &HashMap<Pid, Process>, process: &Process, ancestor: Pid) -> bool {
    let mut parent = process.parent();
    for _ in 0..MAX_DEPTH {
        match parent {
            Some(pid) if pid == ancestor => return true,
            Some(pid) => parent = processes.get(&pid).and_then(Process::parent),
            None => return false,
        }
    }
    false
}

/// The group of a child process by its executable name.
fn group_of(name: &str) -> &'static str {
    let name = name.to_ascii_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| name.contains(w));
    if has(&["sintra-speech"]) {
        "sintra-speech"
    } else if has(&["ffmpeg", "ffprobe"]) {
        "ffmpeg"
    } else if has(&["yt-dlp", "yt_dlp"]) {
        "yt-dlp"
    } else if has(&["chrom", "headless_shell"]) {
        "browser"
    } else if has(&["node", "npx", "npm", "uv", "python", "deno", "bun"]) {
        "mcp"
    } else {
        "other"
    }
}
