# 🧵 Day Quilt

**Find the open spaces between the pieces of a busy day.**

A tiny dependency-free Rust command-line tool that turns overlapping or unordered busy intervals into precise free blocks. Useful for planning focused work without manually double-counting meetings.

## Try it

Requires Rust and Cargo (manifest minimum: 1.70).

```sh
cargo run --locked --offline -- 09:00-17:00 12:00-13:00 09:30-10:45 10:00-11:00 16:30-18:00
```

```text
FREE BLOCKS
09:00-09:30  30 min
11:00-12:00  60 min
13:00-16:30  210 min
Free: 300 min | Busy: 180 min | Longest free: 210 min
```

The first interval is your planning window; every following interval is a busy block. Blocks can overlap, touch, or fall partly outside the window. Times use strict 24-hour HH:MM. The end is exclusive, and `24:00` is valid only at the end of a block. All times refer to one local day, without timezone conversion; split overnight events before using this tool. No calendar connection is needed.

Invalid input exits with code 2 and a readable error. A fully booked window reports zero free minutes. A window with no supplied busy blocks is entirely free.

## Tests

```sh
cargo test --locked --offline
```

Tests cover overlapping, touching, clipped, empty and fully booked schedules, midnight, invalid inputs, and the exact example report.

Part of the [LoIV44 Rust Lab](https://github.com/LoIV44/rust-lab).
