use std::{path::Path, time::Duration};

use hardware_scanner::model::{Bytes, Percent, Pid, Process, ProcessState};

use crate::app::tabs::pins::*;

const OWN_PID: u32 = 4242;

/// A process with only the fields pins look at filled in.
fn process(pid: u32, name: &str, command: &str, cpu: f32, memory: u64) -> Process {
    Process {
        pid: Pid::from_u32(pid),
        memory: Bytes::new(memory),
        name: Path::new(name).into(),
        cpu_usage: Percent::new(cpu),
        gpu_memory: None,
        gpu_usage: None,
        gpu_number: None,
        user: None,
        command: command.into(),
        parent: None,
        state: ProcessState::Running,
        run_time: Duration::ZERO,
        threads: None,
        disk_read: Bytes::new(0),
        disk_write: Bytes::new(0),
    }
}

fn run(query: &str, processes: &[Process]) -> Matched {
    match_processes(query, processes, Pid::from_u32(OWN_PID))
}

fn secs(s: u64) -> Duration {
    Duration::from_secs(s)
}

fn millis(ms: u64) -> Duration {
    Duration::from_millis(ms)
}

fn sample(at: Duration, count: usize) -> Sample {
    Sample {
        at,
        matched: Matched {
            count,
            memory: count as u64 * 10,
            cpu: count as f32,
        },
    }
}

// ---- matcher: matching rules ----

#[test]
fn query_matches_at_start_middle_and_end() {
    let list = [process(1, "x", "alpha beta gamma", 0.0, 1)];
    assert_eq!(run("alpha", &list).count, 1);
    assert_eq!(run("beta", &list).count, 1);
    assert_eq!(run("gamma", &list).count, 1);
}

#[test]
fn matching_ignores_case_in_both_directions() {
    let list = [process(1, "x", "/usr/bin/FireFox", 0.0, 1)];
    assert_eq!(run("firefox", &list).count, 1);
    assert_eq!(run("FIREFOX", &list).count, 1);
    let list = [process(1, "x", "/usr/bin/firefox", 0.0, 1)];
    assert_eq!(run("FireFox", &list).count, 1);
}

#[test]
fn non_matching_process_is_not_counted() {
    let list = [process(1, "x", "alpha", 5.0, 100)];
    let matched = run("beta", &list);
    assert_eq!(matched.count, 0);
    assert_eq!(matched.memory, 0);
}

#[test]
fn empty_command_falls_back_to_name() {
    let list = [process(1, "kworker/0:1", "", 0.0, 0)];
    assert_eq!(run("kworker", &list).count, 1);
}

#[test]
fn name_is_ignored_when_command_is_not_empty() {
    let list = [process(1, "/bin/secret", "something else", 0.0, 0)];
    assert_eq!(run("secret", &list).count, 0);
}

#[test]
fn query_missing_from_the_stored_command_does_not_match() {
    // The scanner cuts commands at MAX_COMMAND_CHARS; whatever was cut off cannot match.
    let stored: String = "a".repeat(400);
    let list = [process(1, "x", &stored, 0.0, 0)];
    assert_eq!(run("needle", &list).count, 0);
}

// ---- matcher: self-exclusion ----

#[test]
fn own_process_is_never_counted() {
    let list = [process(OWN_PID, "soltop", "soltop --flag", 9.0, 900)];
    let matched = run("soltop", &list);
    assert_eq!(matched.count, 0);
    assert_eq!(matched.memory, 0);
    assert_eq!(matched.cpu, 0.0);
}

#[test]
fn excluding_self_keeps_other_matches() {
    let list = [
        process(OWN_PID, "soltop", "soltop", 9.0, 900),
        process(7, "soltop", "soltop-other", 1.0, 100),
    ];
    let matched = run("soltop", &list);
    assert_eq!(matched.count, 1);
    assert_eq!(matched.memory, 100);
}

// ---- matcher: sums ----

#[test]
fn zero_matches_gives_all_zero() {
    let matched = run("nothing", &[process(1, "x", "alpha", 5.0, 100)]);
    assert_eq!(matched.count, 0);
    assert_eq!(matched.memory, 0);
    assert_eq!(matched.cpu, 0.0);
}

#[test]
fn zero_matches_differs_from_one_idle_match() {
    let none = run("zzz", &[process(1, "x", "alpha", 0.0, 0)]);
    let idle = run("alpha", &[process(1, "x", "alpha", 0.0, 0)]);
    assert_eq!(none.count, 0);
    assert_eq!(idle.count, 1);
    assert_eq!(none.cpu, idle.cpu);
    assert_eq!(none.memory, idle.memory);
}

#[test]
fn memory_and_cpu_are_summed_over_matches() {
    let list = [
        process(1, "x", "worker a", 10.0, 100),
        process(2, "x", "worker b", 20.5, 250),
        process(3, "x", "other", 50.0, 9_999),
    ];
    let matched = run("worker", &list);
    assert_eq!(matched.count, 2);
    assert_eq!(matched.memory, 350);
    assert_eq!(matched.cpu, 30.5);
}

#[test]
fn summed_cpu_is_capped_at_100() {
    let list = [
        process(1, "x", "w", 70.0, 1),
        process(2, "x", "w", 60.0, 1),
    ];
    assert_eq!(run("w", &list).cpu, 100.0);
}

#[test]
fn process_counts_once_when_command_and_name_both_match() {
    let list = [process(1, "/bin/firefox", "/bin/firefox --new", 0.0, 10)];
    let matched = run("firefox", &list);
    assert_eq!(matched.count, 1);
    assert_eq!(matched.memory, 10);
}

#[test]
fn new_process_with_zero_cpu_is_counted_but_adds_no_cpu() {
    let list = [
        process(1, "x", "job", 0.0, 10),
        process(2, "x", "job", 12.0, 10),
    ];
    let matched = run("job", &list);
    assert_eq!(matched.count, 2);
    assert_eq!(matched.cpu, 12.0);
}

// ---- pin collection ----

#[test]
fn add_stores_the_query() {
    let mut pins = Pins::new();
    assert_eq!(pins.add("firefox"), Ok(()));
    assert_eq!(pins.pins().len(), 1);
    assert_eq!(pins.pins()[0].query(), "firefox");
}

#[test]
fn three_pins_can_be_added() {
    let mut pins = Pins::new();
    for query in ["a", "b", "c"] {
        assert_eq!(pins.add(query), Ok(()));
    }
    assert_eq!(pins.pins().len(), 3);
}

#[test]
fn fourth_pin_is_refused_and_nothing_changes() {
    let mut pins = Pins::new();
    for query in ["a", "b", "c"] {
        pins.add(query).unwrap();
    }
    pins.record(secs(1), &[process(1, "x", "a", 1.0, 1)], Pid::from_u32(OWN_PID));

    assert_eq!(pins.add("d"), Err(PinError::Full));
    assert_eq!(pins.pins().len(), 3);
    assert_eq!(pins.pins()[0].history.len(), 1);
}

#[test]
fn full_error_has_a_message() {
    assert!(PinError::Full.to_string().contains(&MAX_PINS.to_string()));
    assert!(!PinError::EmptyQuery.to_string().is_empty());
    assert!(!PinError::Duplicate.to_string().is_empty());
}

#[test]
fn empty_and_whitespace_queries_are_rejected() {
    let mut pins = Pins::new();
    assert_eq!(pins.add(""), Err(PinError::EmptyQuery));
    assert_eq!(pins.add("   \t "), Err(PinError::EmptyQuery));
    assert!(pins.pins().is_empty());
}

#[test]
fn surrounding_whitespace_is_trimmed() {
    let mut pins = Pins::new();
    pins.add("  firefox ").unwrap();
    assert_eq!(pins.pins()[0].query(), "firefox");
}

#[test]
fn duplicate_query_is_refused_ignoring_case_and_padding() {
    let mut pins = Pins::new();
    pins.add("firefox").unwrap();
    assert_eq!(pins.add("FireFox"), Err(PinError::Duplicate));
    assert_eq!(pins.add(" firefox "), Err(PinError::Duplicate));
    assert_eq!(pins.pins().len(), 1);
}

#[test]
fn removing_a_pin_frees_a_slot() {
    let mut pins = Pins::new();
    for query in ["a", "b", "c"] {
        pins.add(query).unwrap();
    }
    assert!(pins.remove(1));
    assert_eq!(pins.add("d"), Ok(()));
    assert_eq!(pins.pins().len(), 3);
}

#[test]
fn removing_a_pin_discards_its_history() {
    let mut pins = Pins::new();
    pins.add("a").unwrap();
    pins.record(secs(1), &[process(1, "x", "a", 1.0, 1)], Pid::from_u32(OWN_PID));
    assert!(pins.remove(0));
    pins.add("a").unwrap();
    assert!(pins.pins()[0].history.is_empty());
}

#[test]
fn removing_a_missing_pin_returns_false() {
    let mut pins = Pins::new();
    assert!(!pins.remove(0));
}

#[test]
fn one_scan_updates_every_pin_independently() {
    let mut pins = Pins::new();
    pins.add("fire").unwrap();
    pins.add("fox").unwrap();
    pins.add("nothing").unwrap();
    let list = [process(1, "x", "firefox", 4.0, 40)];
    pins.record(secs(1), &list, Pid::from_u32(OWN_PID));

    let counts: Vec<usize> = pins
        .pins()
        .iter()
        .map(|pin| pin.history.samples().next().unwrap().matched.count)
        .collect();
    assert_eq!(counts, vec![1, 1, 0]);
}

// ---- history: push and read ----

#[test]
fn empty_history_has_no_samples() {
    let history = PinHistory::new();
    assert!(history.is_empty());
    assert_eq!(history.len(), 0);
    assert_eq!(history.samples().count(), 0);
}

#[test]
fn samples_come_back_oldest_first_with_their_values() {
    let mut history = PinHistory::new();
    assert!(history.push(sample(secs(1), 1)));
    assert!(history.push(sample(secs(2), 2)));
    let got: Vec<Sample> = history.samples().copied().collect();
    assert_eq!(got, vec![sample(secs(1), 1), sample(secs(2), 2)]);
}

// ---- history: eviction by age ----

#[test]
fn sample_exactly_one_hour_old_is_kept_and_older_is_evicted() {
    let mut history = PinHistory::new();
    history.push(sample(secs(0), 1));
    history.push(sample(HISTORY_WINDOW, 2));
    assert_eq!(history.len(), 2);

    history.push(sample(HISTORY_WINDOW + millis(1), 3));
    assert_eq!(history.len(), 2);
    assert_eq!(history.samples().next().unwrap().matched.count, 2);
}

#[test]
fn one_push_evicts_every_sample_past_the_window() {
    let mut history = PinHistory::new();
    for s in 0..10 {
        history.push(sample(secs(s), 1));
    }
    history.push(sample(HISTORY_WINDOW + secs(100), 2));
    assert_eq!(history.len(), 1);
}

#[test]
fn dropped_ticks_still_cover_the_whole_hour() {
    let mut history = PinHistory::new();
    // One sample every 10 s for 2 hours: far fewer than 3600 samples per hour.
    for i in 0..=720u64 {
        history.push(sample(secs(i * 10), 1));
    }
    let first = history.samples().next().unwrap().at;
    let last = history.samples().last().unwrap().at;
    assert_eq!(last - first, HISTORY_WINDOW);
}

#[test]
fn more_than_3600_samples_inside_one_hour_are_all_kept() {
    let mut history = PinHistory::new();
    for i in 0..=7_200u64 {
        history.push(sample(millis(i * 500), 1));
    }
    assert_eq!(history.len(), 7_201);
}

// ---- history: gaps ----

#[test]
fn samples_one_tick_apart_have_no_gap() {
    let mut history = PinHistory::new();
    for i in 0..5 {
        history.push(sample(secs(i), 1));
    }
    assert!(history.gaps().is_empty());
    assert_eq!(history.segments().len(), 1);
}

#[test]
fn small_jitter_is_not_a_gap() {
    let mut history = PinHistory::new();
    history.push(sample(millis(0), 1));
    history.push(sample(millis(1_050), 1));
    history.push(sample(millis(2_150), 1));
    assert!(history.gaps().is_empty());
}

#[test]
fn a_dropped_tick_is_a_gap() {
    let mut history = PinHistory::new();
    history.push(sample(secs(0), 1));
    history.push(sample(secs(2), 1));
    assert_eq!(history.gaps(), vec![(secs(0), secs(2))]);
}

#[test]
fn a_large_jump_splits_the_line_without_interpolating() {
    let mut history = PinHistory::new();
    history.push(sample(secs(0), 1));
    history.push(sample(secs(1), 1));
    history.push(sample(secs(6), 1));
    history.push(sample(secs(7), 1));

    assert_eq!(history.gaps(), vec![(secs(1), secs(6))]);
    let segments = history.segments();
    assert_eq!(segments.len(), 2);
    assert_eq!(segments[0].len(), 2);
    assert_eq!(segments[1].len(), 2);
}

#[test]
fn zero_matches_after_a_normal_sample_is_not_a_gap() {
    let mut history = PinHistory::new();
    history.push(sample(secs(0), 3));
    history.push(sample(secs(1), 0));
    assert!(history.gaps().is_empty());
    assert_eq!(history.samples().last().unwrap().matched.count, 0);
}

#[test]
fn several_gaps_are_each_reported() {
    let mut history = PinHistory::new();
    for at in [0, 1, 10, 11, 20] {
        history.push(sample(secs(at), 1));
    }
    assert_eq!(
        history.gaps(),
        vec![(secs(1), secs(10)), (secs(11), secs(20))]
    );
    assert_eq!(history.segments().len(), 3);
}

#[test]
fn window_edges_have_no_gap_without_a_neighbour() {
    let mut history = PinHistory::new();
    assert!(history.gaps().is_empty());
    history.push(sample(secs(5), 1));
    assert!(history.gaps().is_empty());
    assert_eq!(history.segments().len(), 1);
}

#[test]
fn out_of_order_and_equal_timestamps_are_refused() {
    let mut history = PinHistory::new();
    assert!(history.push(sample(secs(10), 1)));
    assert!(!history.push(sample(secs(10), 2)));
    assert!(!history.push(sample(secs(5), 3)));
    assert_eq!(history.len(), 1);
}

// ---- integration ----

#[test]
fn scan_sequence_with_skip_exit_and_return() {
    let own = Pid::from_u32(OWN_PID);
    let running = [process(1, "x", "server --port 8000", 5.0, 100)];
    let gone: [Process; 0] = [];

    let mut pins = Pins::new();
    pins.add("server").unwrap();

    pins.record(secs(0), &running, own);
    pins.record(secs(1), &running, own);
    // Scans at 2..=5 never arrived.
    pins.record(secs(6), &gone, own);
    pins.record(secs(7), &running, own);

    let history = &pins.pins()[0].history;
    assert_eq!(history.gaps(), vec![(secs(1), secs(6))]);

    let counts: Vec<usize> = history.samples().map(|s| s.matched.count).collect();
    assert_eq!(counts, vec![1, 1, 0, 1]);

    let exit = history.samples().nth(2).unwrap();
    assert_eq!(exit.matched.count, 0);
    assert_eq!(exit.matched.memory, 0);
}
