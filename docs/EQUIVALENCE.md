# ML-DSA and Falcon Locks evidence · 2026-12-14

This page describes the earlier isolated predicate. See the [signed Lock comparison](POLICY.md) for original-ELF evidence.

## Reference and coverage

[Upstream revision](https://github.com/toastmanAu/ckb-mldsa-lock/tree/7dc89c7f4d1e6c2f48116082e608f40358986c5c) · [Entry source](https://github.com/toastmanAu/ckb-mldsa-lock/blob/7dc89c7f4d1e6c2f48116082e608f40358986c5c/contracts/mldsa-lock-v2-rust/src/entry.rs) · [Entry history](https://github.com/toastmanAu/ckb-mldsa-lock/commits/7dc89c7f4d1e6c2f48116082e608f40358986c5c/contracts/mldsa-lock-v2-rust/src/entry.rs)

The selected commit parameterizes ML-DSA across three sizes. Do not infer Falcon parameters from the ML-DSA layout.

The structural predicate reads 37 Lock argument bytes through the actual input Lock and validates the single-signer header, signature flag and exact WitnessArgs Lock lengths for ML-DSA-44, 65 and 87 and Falcon-512 and 1024.

The upstream has C and Rust ML-DSA variants plus an external Falcon verifier. Its Falcon manifest refers to a sibling key-vault-wasm path. An exact external dependency pin is still needed for a standalone original build.

## Experiment

Run `./scripts/check.sh` on Linux x86-64. The pinned compiler is `3a591203`, Rust is 1.97.1. Cargo.lock selects ckb-testtool 1.1.1, ckb-script 1.1.0 and ckb-vm 0.24.14. [The fixture](../tests/replay.rs) constructs deterministic cells, code dependencies and witnesses. It checks whole-transaction Script verification and independently replays the selected Type group. Reports require equal scheduler and traced cycles and exits, and verify the exact executing ELF by SHA-256. Each group has one VM and a 100,000,000-cycle measurement ceiling.

This is a CellScript-only predicate experiment. Expected verdicts come from reading the named upstream branch. Original-ELF results are absent. The fixture uses an auxiliary Type group to exercise these rules, and always-success Locks for isolation. Synthetic input and output counts refer to the selected group. Script verification here excludes node-level capacity balance, signature and deployment checks.

[Recorded rows](measurements.json) contain 11 cases with 5 expected accepts and 6 expected rejections. The test checks all rows against the tracked results. The CellScript source has 24 physical lines excluding blanks and full-line comments. Source length does not measure development time.

| Program | ELF bytes | Code cell CKB | Accept cycles, sum | Reject cycles, sum | Peak stack bytes | Peak touched bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| CellScript | 3,760 | 3,821 | 36,259 | 33,677 | 1,712 | 12,288 |

The stack measurement is maximum displacement after argv setup. Touched memory counts distinct 4 KiB guest pages including initialization and syscalls. Neither is host RSS or a worst-case bound. The code cell estimate uses CKB occupied capacity for the measured bytes, a Lock with 20 argument bytes and no Type. It excludes transaction fees and upgrade infrastructure. The measurements cover only the listed inputs. A relative speed or size comparison requires the matching original program.

## Acceptance boundary

It accepts five wire profiles in one test predicate. The upstream binaries each fix a parameter independently. No key-hash comparison, parameter-specific domain separation, signing digest or signature verification is performed. Passing synthetic bytes are not valid signatures.

The independent checker admits structural artifact evidence. Strict ProofPlan issue counts are metadata checks. Review context reads, lifecycle effects and process effects in `target/artifacts/*.elf.meta.json`. No Developer or Architect ProtocolBundle acceptance, signed node run, production authorization, audit or mainnet identity is claimed. A new ELF can change the code hash, Script group identity, dependency path and signing message. A synthetic script hash is fixture-specific. See the [handover checklist](HANDOVER.md).
