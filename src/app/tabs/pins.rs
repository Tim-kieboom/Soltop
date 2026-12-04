//! Pins: saved, case-insensitive substring searches on process command lines.
//!
//! Each pin sums the CPU and RSS of every process it matches and keeps one hour of those sums.
//! This is the UI-free core: it works on plain process slices and timestamps, so it can be
//! tested without a window or a real `/proc`.

use std::{collections::VecDeque, fmt, time::Duration};

use hardware_scanner::model::{Pid, Process};

/// The most pins that can exist at once.
pub const MAX_PINS: usize = 3;
/// How far back a pin's history reaches.
pub const HISTORY_WINDOW: Duration = Duration::from_secs(3_600);
/// Two samples further apart than this have a gap between them: one scan interval and a half,
/// so a single dropped scan counts as a gap while ordinary jitter does not.
pub const GAP_THRESHOLD: Duration = Duration::from_millis(1_500);

/// What one pin saw in one scan.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Matched {
    /// How many processes matched; 0 means "not running".
    pub count: usize,
    /// Summed resident memory in bytes. Approximate: shared pages are counted once per process.
    pub memory: u64,
    /// Summed CPU as a share of the whole machine, capped at 100. A process seen for the first
    /// time reports 0, so short-lived processes are under-reported.
    pub cpu: f32,
}

/// The sums over every process in `processes` whose command line contains `query`.
///
/// Matching ignores case. A process with an empty command line (kernel threads) is matched on its
/// name instead. The process with id `own_pid` is never counted.
pub fn match_processes(query: &str, processes: &[Process], own_pid: Pid) -> Matched {
    let query = query.to_lowercase();
    let mut matched = Matched {
        count: 0,
        memory: 0,
        cpu: 0.0,
    };

    for process in processes {
        if process.pid == own_pid || !process_matches(&query, process) {
            continue;
        }
        matched.count += 1;
        matched.memory = matched.memory.saturating_add(process.memory.as_u64());
        matched.cpu += process.cpu_usage.as_f32();
    }

    matched.cpu = matched.cpu.min(100.0);
    matched
}

/// Whether `process` matches a search: `query` must already be lowercase. Shared with the
/// Processes tab's search box so both match the same way.
pub fn process_matches(query: &str, process: &Process) -> bool {
    if process.command.is_empty() {
        process.name.to_string_lossy().to_lowercase().contains(query)
    } else {
        process.command.to_lowercase().contains(query)
    }
}

/// A sample and when it was taken, as time since an arbitrary fixed start.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    pub at: Duration,
    pub matched: Matched,
}

/// The samples of one pin from the last [`HISTORY_WINDOW`], oldest first.
#[derive(Debug, Default)]
pub struct PinHistory {
    samples: VecDeque<Sample>,
}
impl PinHistory {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a sample and drops those older than the window. A sample that is not newer than the
    /// last one is refused (returns false) so time always moves forward.
    pub fn push(&mut self, sample: Sample) -> bool {
        if self.samples.back().is_some_and(|last| sample.at <= last.at) {
            return false;
        }

        self.samples.push_back(sample);
        while self
            .samples
            .front()
            .is_some_and(|first| sample.at - first.at > HISTORY_WINDOW)
        {
            _ = self.samples.pop_front();
        }
        true
    }

    pub fn len(&self) -> usize {
        self.samples.len()
    }

    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }

    pub fn samples(&self) -> impl Iterator<Item = &Sample> {
        self.samples.iter()
    }

    /// The `(before, after)` timestamps of every gap, oldest first.
    pub fn gaps(&self) -> Vec<(Duration, Duration)> {
        self.samples
            .iter()
            .zip(self.samples.iter().skip(1))
            .filter(|(a, b)| b.at - a.at > GAP_THRESHOLD)
            .map(|(a, b)| (a.at, b.at))
            .collect()
    }

    /// The samples split at every gap, so each run can be drawn as its own line.
    pub fn segments(&self) -> Vec<Vec<Sample>> {
        let mut segments: Vec<Vec<Sample>> = Vec::new();
        for sample in &self.samples {
            let continues = segments
                .last()
                .and_then(|run| run.last())
                .is_some_and(|last| sample.at - last.at <= GAP_THRESHOLD);
            if continues {
                segments.last_mut().expect("checked above").push(*sample);
            } else {
                segments.push(vec![*sample]);
            }
        }
        segments
    }
}

/// One saved search and its history.
#[derive(Debug)]
pub struct Pin {
    query: String,
    pub history: PinHistory,
}
impl Pin {
    pub fn query(&self) -> &str {
        &self.query
    }
}

/// Why a pin could not be added.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinError {
    /// The query is empty or only whitespace, which would match everything.
    EmptyQuery,
    /// A pin with the same query (ignoring case) already exists.
    Duplicate,
    /// [`MAX_PINS`] pins already exist.
    Full,
}
impl fmt::Display for PinError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyQuery => write!(f, "type something to pin"),
            Self::Duplicate => write!(f, "that search is already pinned"),
            Self::Full => write!(f, "at most {MAX_PINS} pins; remove one first"),
        }
    }
}
impl std::error::Error for PinError {}

/// The pins, at most [`MAX_PINS`].
#[derive(Debug, Default)]
pub struct Pins {
    pins: Vec<Pin>,
}
impl Pins {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn pins(&self) -> &[Pin] {
        &self.pins
    }

    /// Pins `query` (surrounding whitespace removed). Nothing changes on error.
    pub fn add(&mut self, query: &str) -> Result<(), PinError> {
        let query = query.trim();
        if query.is_empty() {
            return Err(PinError::EmptyQuery);
        }
        if self.pins.len() >= MAX_PINS {
            return Err(PinError::Full);
        }
        let lowered = query.to_lowercase();
        if self.pins.iter().any(|pin| pin.query.to_lowercase() == lowered) {
            return Err(PinError::Duplicate);
        }

        self.pins.push(Pin {
            query: query.to_owned(),
            history: PinHistory::new(),
        });
        Ok(())
    }

    /// Removes the pin at `index` along with its history; false if there is none.
    pub fn remove(&mut self, index: usize) -> bool {
        if index >= self.pins.len() {
            return false;
        }
        _ = self.pins.remove(index);
        true
    }

    /// Records one scan into every pin's history.
    pub fn record(&mut self, at: Duration, processes: &[Process], own_pid: Pid) {
        for pin in &mut self.pins {
            let matched = match_processes(&pin.query, processes, own_pid);
            _ = pin.history.push(Sample { at, matched });
        }
    }
}
