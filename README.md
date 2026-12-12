# ML-DSA and Falcon Locks in CellScript

**Experimental research.** A partial translation with 11 CellScript CKB-VM scenarios. Paired original-binary replay is outstanding. Do not use these artifacts to control funds.

| Reference | Identity |
| --- | --- |
| Original project | [toastmanAu/ckb-mldsa-lock](https://github.com/toastmanAu/ckb-mldsa-lock) at [`7dc89c7f4d1e6c2f48116082e608f40358986c5c`](https://github.com/toastmanAu/ckb-mldsa-lock/tree/7dc89c7f4d1e6c2f48116082e608f40358986c5c) |
| Original authors | toastmanAu and Phill · [Full upstream history](https://github.com/toastmanAu/ckb-mldsa-lock/commits/7dc89c7f4d1e6c2f48116082e608f40358986c5c) |
| Upstream license | MIT declared in the selected contract Cargo manifests. No repository-wide LICENSE found |
| New implementation | [MIT](LICENSE) · [Attribution and scope](NOTICE.md) |
| Compiler | [CellScript `1f465296`](https://github.com/CellScript-Labs/CellScript/commit/1f465296582894c0269e890a6fd05c8f9fc1e1b8), Edition 2027, authoring v14 |

## Maintainer Invitation

This repository is an independent CellScript implementation of the original protocol, developed as part of the CellScript Grand Translation Programme.

We warmly invite the original authors and maintainers to claim this implementation, contribute to its development, or take over its long-term maintenance. Should the original team wish to adopt the project, we would be happy to arrange maintainer access, hand over maintenance responsibilities and, where mutually agreed, transfer the repository to their preferred GitHub organisation.

We would also be happy to continue supporting the implementation through improvements to CellScript, its compiler and associated developer tools.

Until such an arrangement is established, this repository remains an independent research implementation. It does not imply endorsement by or affiliation with the original protocol team.

## What runs today

The structural predicate reads 37 Lock argument bytes through the actual input Lock and validates the single-signer header, signature flag and exact WitnessArgs Lock lengths for ML-DSA-44, 65 and 87 and Falcon-512 and 1024.

[CellScript source](src/main.cell) · [Original entry](https://github.com/toastmanAu/ckb-mldsa-lock/blob/7dc89c7f4d1e6c2f48116082e608f40358986c5c/contracts/mldsa-lock-v2-rust/src/entry.rs) · [Evidence and limits](docs/EQUIVALENCE.md) · [CellScript feedback](CELLSCRIPT_FEEDBACK.md)

It accepts five wire profiles in one test predicate. The upstream binaries each fix a parameter independently. No key-hash comparison, parameter-specific domain separation, signing digest or signature verification is performed. Passing synthetic bytes are not valid signatures.

## Reproduce

On Linux x86-64, install Git, Bash, Rust via rustup, a C toolchain and standard build tools. The first run needs network access.

```bash
rustup toolchain install 1.97.1 --profile minimal
./scripts/check.sh
```

The script prepares pinned source dependencies locally and runs locked Cargo builds and tests. No sibling CellScript checkout is required. The build writes RISC-V ELF, metadata, lowering records and source maps to `target/artifacts` and passes all four to the independent checker. The replay writes `target/measurements.json` and checks it against the [recorded rows](docs/measurements.json). See [handover notes](docs/HANDOVER.md) before changing a pin.
