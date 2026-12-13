# ML-DSA and Falcon signing groups with frozen witnesses

## 0.40 signed replay

[Compiler b52e7e278](https://github.com/CellScript-Labs/CellScript/commit/b52e7e27804424cbd42f3ed31f51051c5a4ad73a) replaces [the earlier study pin](https://github.com/CellScript-Labs/CellScript/commit/c4a998a866828cec0de1178e6cda8c3317b345a0) for this replay. Eight policy programs retain their deployed identities across six signed rotations and returns. Both modes preserve complete witness slots up to 7,253 bytes and reject all 18 stale commitments. The external programs retain their algorithm-specific signing rules. The signed archive and the original translation pin stay fixed. The signed-admission CI job fetches the two pinned dependencies and runs the full replay.

## Scope

The signed corpus uses eight distinct policy ELFs and their eight external verifiers. The two ML-DSA backends have matching witness lengths. The Falcon return uses a new key for an existing program. Each [transaction](evidence.json) came from the [Failure ABI study](../failure-abi/). The [development compiler](compiler.rev) and [generated SDKs](check.mjs) reproduce the actual policy artifacts and preserve each complete signed transaction. Developer and Architect check separate evidence. The original verifier still performs the cryptographic checks.

| Trial | Operation | Witness bytes in order | Signed transaction bytes |
| --- | --- | --- | ---: |
| RustCrypto | Rotation | 3,766 / 5,295 / 23 / 15 | 9,612 |
| RustCrypto | Return | 7,253 / 16 | 7,603 |
| fips204 | Rotation | 3,766 / 5,295 / 23 / 15 | 9,612 |
| fips204 | Return | 7,253 / 16 | 7,603 |
| Falcon | Rotation | 1,597 / 3,107 / 23 / 15 | 5,255 |
| Falcon | Return | 1,597 / 16 | 1,947 |

The rotation groups have inputs [0, 2] and [1]. Each first witness is a table with a policy-specific Lock field, five input-type bytes and an explicitly present empty output-type field. The continuation at 2 belongs only to the first group. Both groups cover the extra bytes at 3 under their own signed messages. The single-input return has a new extra witness at 1. The [signature transcript](../../docs/WITNESS.md) controls these reads.

### What the builder checks

The [harness](src/main.rs) resolves each input against its actual parent, checks both the upstream and translated ELFs, binds each deployment and groups the inputs by the complete Lock. Recipe keeps the continuation in its physical position. ProtocolBundle treats every slot as frozen, including the tables. A single packer supplies each complete record. That assignment confers no signing authority. The original programs and their raw signatures remain in the verification path.

The programs require zero generated entry bytes. Large records never need to fit inside a native action argument. The policies use bounded reads on the group witness. Each has 33 ProofPlan records, zero strict issues, four inferred context reads and one EXEC operation. The external verifier remains a separate trust assumption. Do not infer signing coverage solely from those four reads.

Each mode rejects 18 individual changes under stale commitments and rejects a Recipe rebound to the upstream code. Each independently reproduces the approved bytes. The [receipt test](../../node/src/receipts.rs) separately checks the real signatures, output data, dependency identities and expected refusals. Each trial includes three rotation controls and four return controls per arm. The evidence reuses the original transactions and adds no new verdict cases.

### Reproduce

Use the [build prerequisites](../../README.md#reproduce), Node 22.18 or later and a full clone with the [historical study](../failure-abi/baseline.rev). Supply Git checkouts containing the development compiler and the [SDK pin](sdk.rev).

```bash
research/mixed-bundle/replay.sh /path/to/CellScript /path/to/ckb-sdk-rust
```

The script extracts both dependencies, builds missing upstream verifiers, regenerates the projections and runs the [offline VM replay](verify.sh) with the newly compiled policies. CI rebuilds the signed study and runs the original public checks separately. These tests do not exercise automatic wallet coordination or demonstrate a live network upgrade.
