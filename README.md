# nonce-gap-tracker

Small Rust CLI for checking account nonces in a JSONL transaction log. I built it while learning how nonce gaps show up after dropped or reordered transactions. It reads one address at a time and prints the missing ranges.

## What it does

- Reads one JSON object per line from the log file.
- Expects `address` as a `0x` hex string and `nonce` as decimal or `0x` hex.
- Normalizes addresses to lowercase before matching.
- Starts gap detection at nonce 0, since account nonces are sequential from zero.
- Reports duplicate nonces once, even if the same nonce appears many times.
- Prints a short text summary with range, gaps, and duplicates.

## Input

```json
{"address":"0xabc","nonce":0}
{"address":"0xabc","nonce":2}
{"address":"0xabc","nonce":2}
{"address":"0xabc","nonce":5}
```

## Usage

```sh
cargo run -- txs.jsonl --address 0xabc
```

Sample output:

```text
address: 0xabc
transactions: 4 (unique: 3)
range: 0..=5
gap: 1..=1 (1 nonce(s))
gap: 3..=4 (2 nonce(s))
duplicate nonce: 2
```

## Edge cases

- Blank lines are skipped.
- Bad JSON fields fail with the line number.
- Unknown flags exit with status 2.
- A log with no matching address prints `range: none` and no gaps.
- Very large missing ranges are shown as start/end pairs, not expanded.
- Addresses are matched as strings after lowercasing; checksum casing is not validated.

## Tests

```sh
cargo test
```

No external crates; `Cargo.toml` has an empty `[dependencies]` section.
