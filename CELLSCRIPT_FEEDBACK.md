# CellScript feedback · ML-DSA and Falcon Locks

## Typed signature records · #149, #150 and #155

The [candidate](research/checked-bytes-v17/) uses a projected flag after the declared length guard. The bounded byte read verifies the selected interval and its Bytes count. The caller maps a length mismatch to 43 and lets terminal decoder failures propagate. The existing eight policy and verifier bindings remain distinct. The cost and exit comparison awaits execution.

## Default build on 0.40 · 2026-12-14

The eight policies share [one layout package](layout/src/main.cell). All 78 paired numeric exits match, including 70 refusals. All eight missing-verifier controls return 5. Parent ELFs measure 6,072 or 6,088 bytes. The [external programs](docs/POLICY.md) still perform the full signature checks. The [compiler pin](compiler.rev) also supplies the byte access library. The check script compares the vendored module with the compiler source. Earlier studies below refer to their recorded revisions.

## High · Signer coverage needs a deployment binding

Two providers use identical ML-DSA payload widths. Selecting a policy from its seal length would lose the provider binding.
At 4b653752c the [deployed review](research/deployed-review/) selects
the SDK from each input and checks the external code dependency.
Both modes agree on 18 requests. A stale dependency fails independently
of message equality. Callers remain responsible for the trust anchor.
The Rust profile can now own fields. Reusing an existing resolved-group
profile in this driver requires an explicit clone.


## Authoring v16 · Migration evidence

All 9 selected entries retained their ELF and EffectFacts digests. Rebuild the package interface, typed evidence and scheduling sidecars together. See the [pinned comparison and reproduction](research/authoring-v16/README.md). The scheduler now requires instance binding. Preserve the historical compiler pin when replaying earlier evidence.

## Large records and shared signing coverage · High · Verified transport

Run [the mixed bundle replay](research/mixed-bundle/) at `c4a998a86`. The 7,253-byte ML-DSA return witnesses and all three sets of rotation records round-trip in both admission modes without adding entry fields. A five-byte input-type field and a present empty output-type survive intact. The first group owns inputs 0 and 2. The other group begins at 1. Both sign the same extra bytes at 3. The application declares one packing operation for those bytes. Track the signature checks separately for each group. Changing the continuation or the extra has different consequences under the original transcript.

Preserve raw transport and bounded reads in #144. Use the [protocol's actual signing rules](docs/WITNESS.md) under #145. Matching field sizes do not establish a common deployment or signing identity. The two-mode test and original VM replay agree for the archived cases. Automatic derivation of these relationships remains open.

## Dynamic EXEC index in proof summaries · Medium · Open

Run `./scripts/check.sh` at 1f465296 and search `target/artifacts/policy.elf.meta.json` for `exec-process-replacement:CellDep#0`. The [signed comparison](docs/policy.json) demonstrates a second execution generation for the verifier at index 1. Its index depends on the runtime search. The expected summary preserves this dependence. Represent a dynamic operand explicitly alongside the hash binding. See the [Fiber case](https://github.com/CellScript-Labs/cellscript-fiber/blob/main/CELLSCRIPT_FEEDBACK.md). Execution still checks the correct hash.

## Native library feature selection · High · Open

**Compiler** [1f465296](https://github.com/CellScript-Labs/CellScript/commit/1f465296582894c0269e890a6fd05c8f9fc1e1b8), package 0.33.0-alpha.2, Rust 1.97.1, Linux x86-64.

A downstream Rust consumer enabling only `vm-runner` with default features disabled fails before compiling the protocol. An isolated empty consumer reproduced 246 compiler errors, including missing imports of base64, clap and colored. The expected outcome is either a working native library or one precise unsupported-feature diagnostic. This repository enables `cli` and `vm-runner` explicitly. CLI integration is a build dependency even when the consumer only needs compilation and VM execution.

See the [unfiled issue candidate and minimal reproducer](https://github.com/CellScript-Labs/cellscript-ickb/blob/main/docs/ISSUE_NATIVE_FEATURES.md). Test the supported library feature combinations in isolation and gate CLI-only imports consistently. The same build configuration is used by all ten initial projects.

### Compiler follow-up · 2026-12-12

The failure remains reproducible on this repository's compiler pin. Local compiler change `af72b53ec` separates the CLI from the native library and adds a standalone VM feature check. A separate Rust consumer with default features disabled compiled with `vm-runner` alone and could reference the compiled ProtocolBundle checker. The native feature matrix and the host build of the WASM feature passed. Recheck at a published revision before retiring the compatibility entry.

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

## Dynamic EXEC follow-up · 2026-12-12

Local compiler change `79b5b531c` renders `CellDep#$position` in the obligation and ProofPlan. That intermediate build still emitted zero in the numeric projection. A separate VM-only consumer compiled `policy`, `policy44`, `policy87`, `policyF44`, `policyF65`, `policyF87`, `policy512`, `policy1024` with fail-closed code generation denied, validated each result and checked the strict proof report. All selected ELF bytes matched the pinned compiler. The change affects review metadata and can change verification identities. The issue remains open on the public pin.

Local compiler `5ee88b677` removes that projection. Metadata schema 80 requires `provenance.index` in every runtime access and uses provenance v2. The independent checker rejects schema 79, a missing selector and a reintroduced top-level `index`. Rebuild proof records and metadata-bound bundles on upgrade. The same VM-only checks passed again with byte-identical ELF output. The public compiler pin and archived evidence remain unchanged.

## Witness layout and signing coverage · Integration review

With compiler `1f465296` and the [pinned reference](upstream.rev) run `cargo test --locked --test witness` after preparing the project. The [inventory](docs/witness.json) covers 12 application transactions and 36 slots, including 12 extras. The paired layouts, Lock and Type group positions and archived fingerprints pass. The branch-specific [witness policy](docs/WITNESS.md) lists signing and trust boundaries. The tests concern this corpus. Generic read coverage, conflicting writers and the signing order for new combinations still need review. Record any divergence with the exact upstream payload, reader, signing transcript and independent replay before assigning a compiler regression.

## ProtocolBundle witness encoding · High for SDK composition · 2026-12-12

With [the pinned compiler](compiler.rev) at `1f465296`, run `cargo test --locked --test witness committed_witness_layouts -- --exact` after dependency preparation. Inspect `/cellscript/0/tx/witnesses/2` in [the signed receipt](docs/signed-falcon.json). Expect the builder to preserve the original 23-byte payload. Slot 2 continues the first Lock group. Both that continuation and the extra at slot 3 are covered by the [protocol's signing procedure](docs/WITNESS.md). A table wrapper changes the signed bytes. Counts include all three verifier suites.

The [SDK signing evidence](https://github.com/CellScript-Labs/CellScript/blob/1f465296582894c0269e890a6fd05c8f9fc1e1b8/crates/cellscript-ckb-adapter/src/protocol_bundle.rs#L1170) requires a canonical `WitnessArgs` at each position. In [the local corpus](docs/witness.json), 0 of 12 application transactions round-trip all slots through that codec. The [test](tests/witness.rs) verifies 18 standard tables, 0 raw empty slots and 18 other payloads outside the table codec. The decoder check measures representation only. The [signed study](docs/SIGNED_NODE.md) checks execution.

The [shared issue candidate](https://github.com/CellScript-Labs/cellscript-cobuild/blob/0575c0b5878ed6d2aad435c703999e1086f2e93c/docs/ISSUE_RAW_WITNESSES.md) proposes explicit encoding and byte ownership before signing. Keep the current checks on standard tables and require every unassigned byte to stay fixed. Do not infer a protocol from a decoding failure.

## 0.40 follow-up · observable rejection order

**High impact for protocol compatibility.** The public compiler `1f465296582894c0269e890a6fd05c8f9fc1e1b8` preserved the decision but lost the expected exit in 48 of 70 rejected cases. Replaying the unannotated source on the immediate control and development builds retained those failures. The [mapped trial](research/failure-abi/) on `788968d6f1bdc04d3e7ba85af533309e0ecf8112` restores all 78 selected exits. The upstream programs and fixtures remain pinned. This is an opt-in result for [CellScript #143](https://github.com/CellScript-Labs/CellScript/issues/143).

Remove the Lock field or append a byte in each policy fixture. Preserve the bounded decoder and check the protocol length before the compiler-generated bound rejects. A typed decoder failure would remove this repeated wire-layout check.

**Performance and maintenance.** Each of the eight ELFs grows by 304 bytes and requires 48 additional peak stack bytes. Accepted costs include changed signatures and range from 232 to 2,433 additional cycles per profile. The strict no-increase target remains open. Measure each new precondition separately before claiming zero overhead. Use the [commands and raw data](research/failure-abi/README.md) to repeat the comparison. The ordinary build cannot run the development comparison until its compiler is available independently.

The parent accounts for 10983 additional cycles across eight successes. The original verifier changes by -1757 and the scheduler and loader by 608. The [per-generation comparison](research/failure-abi/README.md#where-the-successful-cycles-went) separates those terms. A group total alone overstates or understates the overhead of the policy.

## 0.40 signed replay · b52e7e278 · Verified scope

Run the [signed study](research/mixed-bundle/) with the pinned compiler and SDK. Eight policy programs retain their deployed identities across six signed rotations and returns. Both modes preserve complete witness slots up to 7,253 bytes and reject all 18 stale commitments. The external programs retain their algorithm-specific signing rules. This result covers completed transactions. It leaves automatic signing and untested compositions open.

## Checked lock extent and the mapped policy ABI

[The eight policy replays](research/lock-extent/README.md) at compiler
3e70e3d45 preserve all 78 upstream exit codes. The checked guard removes
the hand-computed envelope offset and keeps malformed payload failures
inside the bounded decoder. Independent checking now admits the branded
group input. Each parent uses 16 additional stack bytes and 56 to 64
additional ELF bytes. The signed-node evidence remains at its original pin.

## Checked lock extent after branch fusion · 6c5ba6294

[Replaying all eight policies](research/fused-conditions/) removes the
previous stack increase and saves 16 ELF bytes per parent. The parent
uses at most the baseline instruction count and cycles on all 78 pairs.
Nine group totals still increase. The per-generation trace attributes
those increases to the original verifier running on changed inputs.
Keep measuring both terms when changing a signed policy identity.

## Dual-mode admission · compiler 48f9aa41b

The [paired SDK replay](research/dual-sdk/) checks the same frozen
transactions against compiled-source and independent admission. Earlier
driver assumptions must follow the measured entry and receipt pin.
The new replay checks both complete proof and effect digests and
preserves the native and external witness boundaries.

### Resolved group type fields require two lengths (P1)

At 836d0300d the general resolved-input review could cover the raw
transaction, all observed Cells and extras. It could not express the
first witness's packed type fields followed by non-adjacent group
continuations. Replace a present empty output type with an absent
one. A payload-only review would report equality. The original
verifier hashes a different message.

[The paired replay](research/resolved-group/) at 7c593a89b checks the
packed type fields with independent little-endian lengths and the exact
Lock group. Every signer digest matches on both deployments of each
family. Keep seal verification and code identity in the application
and deployed verifier.

## Shared guard measurements · 2150ee262

The [fixed identity comparison](research/checked-extent/) reproduces
the nine higher Data2 totals and isolates the parent change. Two sets
of 78 byte-matched transactions each saved 426 cycles overall. No pair
increased resource use under a fixed identity. Keep the external
deployment cost and the isolated helper result separate.

## P2 · Resolved Lock review in a generated wallet

At CellScript `b833c00f7`, generate a TypeScript builder and try to
reconstruct a signing digest from a packed transaction and its resolved
inputs for ML-DSA and Falcon. The packed-span API lacks previous outputs
and the external Lock's witness normalization. Applications had to
duplicate the update order to reproduce the reference digest.

At `758b09883`, run the [wallet replay](research/wallet-coverage/).
The generated `reviewResolvedLockMessage` accepts authenticated input
records and an explicit profile. 18 Lock profiles from 12 transactions matched. All 54 controlled changes to the head seal, input data or OutPoint produced the expected results in each mode.
Keep the independent Rust comparisons when changing serialization or
normalization. Wallets still own the trust decision for resolved cells.

## Medium · Relocating a source tree changes the approval session

At a423151b0 run the [resolved session replay](research/resolved-session/)
from two different directories. The stored source path changes the
metadata hash. The same keys, transaction and policy yield different
bundle hashes and session IDs. The driver now checks every portable request
field and requires the adapter to refuse the old response. All 18 SDK
reviews matched. Document this distinction for wallet storage. Always
reconstruct authority and validate the proof before considering reuse.
