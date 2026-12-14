# Projecting the signed flag on Authoring v17

**VM comparison passed.** The [ML-DSA-65 candidate](src/main.cell) defines a
fixed record and derives the Lock width with `encoded_size::<SignedWire>()`.
The [source generator](prepare.mjs) instantiates the same reader for the
eight [pinned policies](source.rev). It checks each total against the
existing width and preserves the provider-specific parameter and verifier.

| Family | Flag bytes | Key bytes | Signature bytes | Total bytes |
| --- | ---: | ---: | ---: | ---: |
| ML-DSA-44, both providers | 1 | 1,312 | 2,420 | 3,733 |
| ML-DSA-65, both providers | 1 | 1,952 | 3,309 | 5,262 |
| ML-DSA-87, both providers | 1 | 2,592 | 4,627 | 7,220 |
| Falcon-512 | 1 | 897 | 666 | 1,564 |
| Falcon-1024 | 1 | 1,793 | 1,280 | 3,074 |

The existing shared preflight tests the declared Lock end. A mismatch
maps directly to `PolicyError::InvalidLockLength` (43). A match leads immediately
to a bounded byte read on the same group input. The decoder checks the
table and the Bytes count. Since the first interval starts at 16 and
ends at 20 plus the expected width, its verified payload has exactly
that width. This removes one explicit size query. A decoder failure
retains its runtime identity. The [compiler controls](https://github.com/CellScript-Labs/CellScript/blob/1cc0aca72963cfc32ae3f50d6d7341f0986e9873/tests/structured_witness_views.rs)
include a second length error assignment to distinguish policy exit 43
from truncation with the same number. Full signature checks remain with
the [external programs](../../docs/POLICY.md).

## Measured results

The initial helper returned a tagged value for one flag. It increased
cycles on 40 early exits per fixed series. Applying the typed guard at
the caller before projecting the flag removed that temporary. The
[rerun](cost.json) recorded no increases on any measured path, including
the instruction counts. All eight provider tests passed. Each fixed
series saved 114 parent ECALLs and 72,158 group cycles.

| Series | Cases | Before cycles | After cycles |
| --- | ---: | ---: | ---: |
| Fixed 0x45 | 78 | 204,494,349 | 204,422,191 |
| Fixed 0x61 | 78 | 204,486,969 | 204,414,811 |
| Data2 with missing delegates | 86 | 204,577,626 | 204,481,783 |

## Replay

Use a full checkout with the reference programs from `scripts/reference.sh`,
Node 22, TypeScript and a CellScript checkout containing [compiler.rev](compiler.rev).
Supply a checkout containing CKB Rust SDK v5.1.0 and run
`./research/checked-bytes-v17/replay.sh /path/to/CellScript /path/to/ckb-sdk-rust`.
The script stages both snapshots, refreshes only the candidate's package
locks, and retains generated sources, builds and observations in the
printed trial directory.

The [build driver](compile.mjs) records both admission modes and checks
guest images, generated SDKs, proof records, effects, verifier declarations
and failure assignments. The [earlier harness](../checked-extent/) supplies
78 Data2 cases and eight missing-verifier controls. Each of the 78 cases
also runs under two fixed Type identities in isolated contexts. These 156
pairs require identical packed transactions, resolved input, signed
message, witness, Script hash and external VM generation. Every executed
program is identified by digest.

The [comparison](compare.mjs) reports parent instruction and syscall costs,
ELF size, stack and touched memory. A valid signature must use fewer parent
ECALLs. The comparison checks ELF size once per policy. Fixed pairs
must keep group cycles, parent stack and touched bytes within the
control. Instruction and syscall subtotals explain the group cost and
carry no separate ceiling. Data2 can
change the signed message when the parent image changes. Its aggregate
costs include the eight missing-verifier controls and are reported
separately. This is a VM study with synthetic fixtures. Previous signed
node evidence applies to the recorded deployments only.
