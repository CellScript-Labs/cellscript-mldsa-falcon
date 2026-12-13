# Declared lock length and terminal decoding

The [source rewrite](compile.mjs) replays the [mapped policy trial](../failure-abi/README.md)
on Edition 2027. Both arms use the same eight policy manifests, original
verifier programs and mapped errors. The candidate uses a branded group
input and the [checked byte module](checked.cell) from [compiler.rev](compiler.rev).
For example, the ML-DSA-65 guard becomes

```cellscript
require lock_end_matches(input, 5262) else PolicyError::InvalidLockLength;
let bytes = witness::bounded_lock(input, 5262);
require bytes.size == 5262 else PolicyError::InvalidLockLength;
```

The guard maps a short header or unexpected end offset to 43. It leaves
the bounded decoder responsible for the actual framing. The decoded
length and signing flag checks retain their original order. Checking the
entire WitnessArgs table in the guard could change the first observable
failure. The old Script argument checks still run before the guard.

## Replay

Prepare the repository and run `./scripts/reference.sh` from the root.
Set `CELLC` to an absolute path to the pinned compiler, select Node 22,
then run `./replay.sh` here. This extracts [source.rev](source.rev) in a
temporary tree and [adapts the existing VM test](measure.patch) to run the
upstream program and both policies. The repository's host dependencies
supply the fixture signers and tracing tools. Both policy ELFs come from
`CELLC`. The replay independently verifies all sixteen policy artifacts
and compares the full [measurement record](measurements.json).

## Observations

Every arm accepted eight signed fixtures and rejected the same 70
negative cases with the same exit bytes. Eight additional missing-verifier
pairs returned 5 in both policies. Both policies delegated 30 of the 78
cases. The runner checks each VM generation against its expected ELF
digest and checks the verifier data hash against the upstream program.
All eight failure ABI tables, selected EffectFacts and verifier declarations
matched. Each policy went from 33 to 32 ProofPlan records with zero strict
issues.

| Metric for 78 paired fixtures | Explicit preflight | Checked helper |
| --- | ---: | ---: |
| Sum of group cycles | 204,556,224 | 204,559,102 |
| Sum of parent instructions | 98,503 | 99,481 |
| Parent stack bytes | 2,992 | 3,008 |
| Parent ELF bytes for Falcon-512 | 5,944 | 6,000 |
| Other parent ELF bytes | 5,960 | 6,024 |

Measured parent pages and transaction lengths match in all pairs.
Deployment identities and signing digests changed for all 78 pairs.
The test signer generates a fresh fixture for each arm. The changed
messages can also change the work in the upstream verifier, so the group
cycle delta includes both effects. The parent still has measurable
overhead. This study covers local CKB-VM execution only. Historical node
receipts remain at their original pin.
