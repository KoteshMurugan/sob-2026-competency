# Summer of Bitcoin 2026 — Smite Competency Test

**Applicant:** Kotesh Murugan
**Project:** Interactive Transaction (Dual Funding) Fuzzing for Lightning Implementations in Smite
**Mentor:** Matt Morehouse

This repository contains my answers to the Smite competency test for SoB 2026.

## Test 1 — Smite Quick Start coverage report

I followed the official Smite Quick Start to fuzz one target and scenario with AFL++ Nyx mode (`cln` × `dual_funding`) on a GCP `n2-standard-4` VM (4 vCPUs, 16 GB RAM, nested KVM), then generated an LLVM source-based coverage report from the resulting AFL++ corpus using `scripts/coverage-report.sh`.

**Hosted coverage report (LLVM source-based, multi-file):** <https://koteshmurugan.github.io/Coverage_Report_LND_EncryptedBytes/>

**Campaign summary:**

| Metric | Value |
| --- | --- |
| Target / scenario | `cln` × `dual_funding` |
| Fuzzer | AFL++ 4.41a, Nyx mode |
| Function coverage | 36.17% (3009 / 8320) |
| Line coverage | 24.51% (33896 / 138286) |
| Region coverage | 25.47% (35061 / 137664) |
| Branch coverage | 17.52% (9186 / 52446) |

The report is hosted in its own dedicated repo ([Coverage_Report_LND_EncryptedBytes](https://github.com/KoteshMurugan/Coverage_Report_LND_EncryptedBytes)) so the multi-file LLVM HTML stays out of this code repo.

## Test 2 — BOLT 2 interactive transaction state machine

See [`bolt2-interactive-tx.md`](./bolt2-interactive-tx.md) for a description of the interactive transaction construction state machine: which messages can be sent in what order, how serial-ID parity governs roles, and how negotiation terminates (success via mutual `tx_complete`, abort via `tx_abort`, and the RBF restart path).

## Test 3 — Rust function building a simple Bitcoin transaction

See [`src/lib.rs`](./src/lib.rs) for `build_simple_tx`, a function that constructs an unsigned Bitcoin transaction with one input and one output using the [`bitcoin`](https://crates.io/crates/bitcoin) crate. A unit test in the same file builds a real transaction against a signet bech32 address and asserts the resulting structure.

Run the test with:

```sh
cargo test
```
