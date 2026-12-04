# Key-value store

A crash-safe embedded time-series key-value store in Rust, using only the standard library.

Status: starter skeleton only. No store features yet; the design below is planned and under review.

## What it is
A store for time-stamped data such as sensor logs. Keys are a series ID plus a timestamp. Files are
grouped by time window, and old data is removed by dropping whole files (retention).

## The hard part: late data
A late reading can reach into an old time window while snapshots are open and a merge may crash.
Open snapshots must keep their view, and confirmed writes must be neither lost nor duplicated.

## Design
- Write-ahead log, then an arena-backed memtable that is freed all at once after a durable flush
- Per-window file groups
- Merges write and sync new files first, then record the switch in a checksummed manifest,
  and delete old files only after that record is durable
- Snapshots and range scans
- Python binding through a C ABI (ctypes), used for testing; a small local view for results

## How it will be tested (goals, not yet met)
- Fault-injecting file layer: torn writes, lost unsynced data, fsync that reports success without saving
- Crash-state enumeration for merges that include late data: for small bounded cases, every disk state
  allowed by the crash model (unsynced writes lost, torn or reordered) is recovered and checked
- For a lying fsync, the goal is to detect damage and never return wrong data silently
- Recovered data is compared with an in-memory model, including snapshot reads (100,000 random operations)
- 1,000 kills, including during late-data merges, lose no confirmed write
- Sustains 100,000 writes per second

## Plan by session
1. Log, writes and recovery (first milestone: confirmed writes survive a kill and restart)
2. Arena memtable and per-window files
3. Merges, manifest switch and late data
4. Snapshots, range scans and retention
5. Fault-injecting file layer and crash-state enumerator
6. Python binding, model tests, kill tests, speed and results view

## Out of scope
Lock-free reads and a thread-schedule explorer.
