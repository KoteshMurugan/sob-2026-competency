# Summer of Bitcoin 2026 — Smite Competency Test

**Applicant:** Kotesh Murugan
**Project:** Interactive Transaction (Dual Funding) Fuzzing for Lightning Implementations in Smite
**Mentor:** Matt Morehouse

This repository contains my answers to the Smite competency test for SoB 2026.

## Test 1 — Smite Quick Start coverage report

I followed the official Smite Quick Start to fuzz one target and scenario with AFL++ Nyx mode (`lnd` × `encrypted_bytes`) on a GCP `n2-standard-4` VM with nested KVM enabled, then generated an LLVM source-based coverage report from the resulting AFL++ corpus using `scripts/coverage-report.sh`.

**Campaign summary:** ~12h run time, 34 cycles completed, 726 corpus inputs, 25,216 edges discovered, 0 crashes, 0 hangs, 95.75% stability.

**Hosted coverage report (Go source coverage, single-page HTML):** <https://koteshmurugan.github.io/sob-2026-competency/coverage.html>

The raw HTML file is also in this repo at [`coverage.html`](./coverage.html).

## Test 2 — BOLT 2 interactive transaction state machine

See [`bolt2-interactive-tx.md`](./bolt2-interactive-tx.md) for a description of the interactive transaction construction state machine: which messages can be sent in what order, how serial-ID parity governs roles, and how negotiation terminates (success via mutual `tx_complete`, abort via `tx_abort`, and the RBF restart path).

## Test 3 — Rust function building a simple Bitcoin transaction

See [`src/lib.rs`](./src/lib.rs) for `build_simple_tx`, a function that constructs an unsigned Bitcoin transaction with one input and one output using the [`bitcoin`](https://crates.io/crates/bitcoin) crate. A unit test in the same file builds a real transaction against a signet bech32 address and asserts the resulting structure.

Run the test with:

```sh
cargo test
```
