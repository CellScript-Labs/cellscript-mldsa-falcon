# ML-DSA and Falcon signing groups with frozen witnesses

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

Use the [build prerequisites](../../README.md#reproduce), Node 22.18 or later and a full clone with the [historical study](../failure-abi/baseline.rev). Supply Git checkouts containing the development compiler and the [SDK pin](sdk.rev). The compiler commit may be unavailable on the public remote.

```bash
research/mixed-bundle/replay.sh /path/to/CellScript /path/to/ckb-sdk-rust
```

The script extracts both dependencies, builds missing upstream verifiers, regenerates the projections and runs the [offline VM replay](verify.sh) with the newly compiled policies. CI runs the original public study and checks saved relationships with `node research/mixed-bundle/check.mjs --records-only`. These tests do not exercise automatic wallet coordination or demonstrate a live network upgrade.
