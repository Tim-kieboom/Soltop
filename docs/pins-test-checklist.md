# Pins: core test checklist

A pin is a saved, case-insensitive substring search on a process's command line. It tracks summed CPU and RSS of all matches over the last hour (in memory only).

## Decisions

- Match on `Process::command`; fall back to `name` when `command` is empty.
- Soltop's own PID is excluded.
- Hard cap of 3 pins; the fourth is refused with a message (no eviction).
- RSS is summed and labeled approximate (shared pages are double-counted).
- CPU is summed and capped at 100. `cpu_usage` is already a share of the whole machine, so it is not divided by core count.
- A process's first scan reports 0 CPU; this under-reporting is accepted and documented.
- `command` is cut at `MAX_COMMAND_CHARS` (400); a query only present past that never matches.
- Zero matches is a real 0 shown as `0 procs`. A gap means no scan arrived for that tick.
- History is timestamped, evicted by age (1 hour), not by count.

## 1. Matcher (query + processes -> count, RSS sum, CPU sum)

Matching
- [x] Substring found in the middle, at the start and at the end of `command`
- [x] Case-insensitive both ways (`FireFox` vs `firefox`, and `firefox` vs `/usr/bin/FireFox`)
- [x] Non-matching process is not counted
- [x] Empty `command` falls back to `name` (query `kworker` matches name `kworker/0:1`)
- [x] Fallback only when `command` is empty (non-empty command without the query does not match via name)
- [x] Query missing from the stored (already cut) command does not match; the cut itself lives in the scanner and is not unit-tested

Self-exclusion
- [x] Process with pid == current pid is never counted, even when it matches (query `soltop`)
- [x] Excluding self does not affect other matches

Sums
- [x] Zero matches -> count 0, RSS 0, CPU 0
- [x] Zero matches is distinguishable from one idle match (count 0 vs count 1 with CPU 0)
- [x] RSS is the plain sum of `memory` over matches
- [x] CPU is the sum of `cpu_usage` over matches
- [x] Summed CPU capped at 100
- [x] A process counts once even if both command and name match
- [x] New process with `cpu_usage` 0 is counted but adds 0 CPU (documented under-reporting)

## 2. Pin collection (add, cap, validation)

- [x] Adding to an empty collection stores the query
- [x] Three pins can be added
- [x] Fourth is refused, collection unchanged, existing history kept
- [x] Refusal error carries a message for the UI
- [x] Empty query rejected
- [x] Whitespace-only query rejected
- [x] Decided: surrounding spaces are trimmed
- [x] Decided: duplicates refused, ignoring case and padding
- [x] Removing a pin frees a slot
- [x] Removing a pin discards its history
- [x] One scan updates every pin independently (overlapping queries both count the same process)

## 3. Timestamped history (push, eviction, gaps)

Push and read
- [x] Empty history reports no samples
- [x] Samples come back oldest first
- [x] Each sample keeps count, RSS and CPU with its timestamp

Eviction by age
- [x] Boundary: exactly one hour old kept, older evicted (test fixes the boundary)
- [x] One push evicts all samples past the window
- [x] With dropped ticks, history still spans one hour of time
- [x] 3,601 samples inside one hour are all kept (age, not count)
- [x] Decided: no count bound; age only

Gaps
- [x] Samples one tick apart -> no gap
- [x] Small jitter (e.g. 1.05 s) -> no gap (fixes the threshold)
- [x] Large jump (e.g. 5 s) -> gap between those samples
- [x] A gap is reported as a gap, not interpolated
- [x] A zero-match sample after a normal one is a real zero, not a gap
- [x] Multiple gaps are each reported
- [x] Gap at the window edges: none (no neighbor)
- [x] Out-of-order or equal timestamps are refused (push returns false)

## 4. Integration (no UI)

- [x] Sequence of fake scans: match, match, skipped (big timestamp jump), process exits (zero matches), process returns -> gap between samples 2 and 3, a real 0 with count 0 for the exit, normal sample after return

## Open for the UI phase

- Searcher input layout
- Pin row design (count next to sum, "approx" label)
- Whether the sampler hooks in at `App::load_new_info` (`src/app/mod.rs`)
