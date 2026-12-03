# Advent-of-Code

I upload my solutions to https://adventofcode.com/

## 2026 Rust solutions

Run the existing Day 1 solutions from their input directory:

```powershell
cd 2026/01
cargo run --bin 2026-01-01
cargo run --bin 2026-01-02
```

For new solutions, Cargo automatically discovers files named
`2026/src/bin/<binary-name>/main.rs` without changes to the manifest. For
example, put Day 2 part 1 in `2026/src/bin/02-01/main.rs`, keep its input in
`2026/02/input.txt`, and run it from `2026/02` with `cargo run --bin 02-01`.
Cargo reads relative input paths from the current directory.
