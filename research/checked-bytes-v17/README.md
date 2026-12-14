# Projecting the signed flag on Authoring v17

**Pending execution.** The [ML-DSA-65 candidate](src/main.cell) defines a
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
returns `FlagRead::WrongLength`, mapped to 43. A match leads immediately
to a bounded byte read on the same group input. The decoder checks the
table and the Bytes count. Since the first interval starts at 16 and
ends at 20 plus the expected width, its verified payload has exactly
that width. This removes one explicit size query. A decoder failure
retains its runtime identity. The [compiler controls](https://github.com/CellScript-Labs/CellScript/blob/ecdb980f6aa275bb1df6ba03a6d614eec483c67f/tests/structured_witness_views.rs)
include a second length error assignment to distinguish policy exit 43
from truncation with the same number. Full signature checks remain with
the [external programs](../../docs/POLICY.md).

## Replay

Use a full checkout with the reference programs from `scripts/reference.sh`,
Node 22, TypeScript and a CellScript checkout containing [compiler.rev](compiler.rev).
Run `./research/checked-bytes-v17/replay.sh /path/to/CellScript`.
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
ECALLs. A fixed pair must also avoid increasing total cycles. Data2 can
change the signed message when the parent image changes. Its aggregate
costs include the eight missing-verifier controls and are reported
separately. This is a VM study with synthetic fixtures. Previous signed
node evidence applies to the recorded deployments only.
