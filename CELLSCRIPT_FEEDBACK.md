# CellScript feedback · ML-DSA and Falcon Locks

## Dynamic EXEC index in proof summaries · Medium · Open

Run `./scripts/check.sh` at 1f465296 and search `target/artifacts/policy.elf.meta.json` for `exec-process-replacement:CellDep#0`. The [signed comparison](docs/policy.json) demonstrates a second execution generation for the verifier at index 1. Its index depends on the runtime search. The expected summary preserves this dependence. Represent a dynamic operand explicitly alongside the hash binding. See the [Fiber case](https://github.com/CellScript-Labs/cellscript-fiber/blob/main/CELLSCRIPT_FEEDBACK.md). Execution still checks the correct hash.

## Native library feature selection · High · Open

**Compiler** [1f465296](https://github.com/CellScript-Labs/CellScript/commit/1f465296582894c0269e890a6fd05c8f9fc1e1b8), package 0.33.0-alpha.2, Rust 1.97.1, Linux x86-64.

A downstream Rust consumer enabling only `vm-runner` with default features disabled fails before compiling the protocol. An isolated empty consumer reproduced 246 compiler errors, including missing imports of base64, clap and colored. The expected outcome is either a working native library or one precise unsupported-feature diagnostic. This repository enables `cli` and `vm-runner` explicitly. CLI integration is a build dependency even when the consumer only needs compilation and VM execution.

See the [unfiled issue candidate and minimal reproducer](https://github.com/CellScript-Labs/cellscript-ickb/blob/main/docs/ISSUE_NATIVE_FEATURES.md). Test the supported library feature combinations in isolation and gate CLI-only imports consistently. The same build configuration is used by all ten initial projects.

## Exit compatibility inventory · Medium · Open

Run `./scripts/check.sh` with compiler `1f465296` and the pinned dependencies. Inspect the [paired observations](docs/policy.json) for the [translated entry](policy/src/main.cell). For example, `BadHeader` returns 44 upstream and 5 in the translation. A client using the upstream numeric error table would need a stable way to distinguish these failures. Six numeric mismatches recur in the same positions in each of the [eight profile files](docs/POLICY.md), for 48 across 78 pairs. The ML-DSA backend mismatch rejects with 46 on both sides. The same absent-field diagnostic also appears in all three [node trials](docs/SIGNED_NODE.md).

Rows below are one-based positions in the paired array. Only differing exits are shown. Preserve the observed number and check the failing condition using the trace and the matching artifact before assigning a business meaning. See the [cross-project SDK issue candidate](https://github.com/CellScript-Labs/cellscript-nervina-dex/blob/2b8dfef792685256ae507d7c6b1dfc1036c25c5c/docs/ISSUE_EXIT_DIAGNOSTICS.md).

| Row | Fixture | Upstream exit | Translated exit |
| ---: | --- | ---: | ---: |
| 4 | `BadHeader` | 44 | 5 |
| 5 | `WrongVariant` | 40 | 5 |
| 6 | `Unsigned` | 43 | 5 |
| 7 | `Short` | 43 | 5 |
| 8 | `Extra` | 43 | 68 |
| 9 | `MissingLock` | 43 | 67 |

## Personalized message and key commitments · High · Open

Run `./scripts/check.sh` on compiler `1f465296` and compare the [transaction stream](node/src/transcript.rs) and [argument binding](node/src/authorization.rs) with the [parent Lock](policy/src/main.cell). The protocol needs `ckb-mldsa-msg`, `ckb-mldsa-sct`, `ckb-falcon-msg` and `ckb-falcon-sct` as BLAKE2b initialization parameters. The pinned source interface cannot supply these personalizations. The parent must retain the external verifier for both commitments as well as signature verification. All six cross-backend signature controls use the intended public key and reject. Recording only the parameter flag would fail to specify the signer's framing.

A bounded ordered byte stream with explicit initialization parameters and machine-readable signing context would let tools reproduce these digests. Keep signature verification as a separate guarantee. See the shared [Co-Build issue candidate and minimal vector](https://github.com/CellScript-Labs/cellscript-cobuild/blob/main/docs/ISSUE_SIGNING_DOMAINS.md) and [node measurements](docs/SIGNED_NODE.md).
