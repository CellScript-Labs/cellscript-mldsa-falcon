# ML-DSA and Falcon Locks in CellScript

Authoring v17 is now the default. The eight policies derive their five packed widths from SignedWire and project the signed flag through the bounded Lock view. Each policy retains its own parameter identifier and pinned external verifier. [RustCrypto](docs/signed.json), [FIPS 204](docs/signed-fips204.json) and [Falcon](docs/signed-falcon.json) have fresh signed node receipts. The [original wire comparison](research/checked-bytes-v17/) retains its own compiler pin.

[Signed replay on 0.40](research/checked-v17/) covers 9 entries and 251 proof records in each admission mode. Both modes passed 34 generated SDK tests. The report identifies the programs exercised on a fresh local chain.

**Default build at ff66ab05** · The eight policies share [one layout package](layout/src/main.cell). All 78 paired numeric exits match, including 70 refusals. All eight missing-verifier controls return 5. Parent ELFs measure 6,072 or 6,088 bytes. The [external programs](docs/POLICY.md) still perform the full signature checks.

[Signing checkpoints](research/checkpoint-review/) · Three deployments covered two ML-DSA providers and Falcon. Both SDKs reconstructed 18 intermediate or complete candidates.

[Signing session v5](research/resolved-session/) · 18 generated SDK reviews matched the signed messages. Both signer orders produced identical transactions.

[Checked witness costs](research/checked-extent/) · Two fixed Type identities isolate the guard on 156 byte-matched pairs. The Data2 series keeps all nine higher verifier costs visible.

[Resolved group messages](research/resolved-group/) · Two sets of 18 signer records distinguish absent and present-empty fields and check non-adjacent group coverage.

[Native reimplementation and interoperability](docs/NATIVE.md) · New deployments prioritize equivalent authority, business outcomes and asset flows. Existing clients and Cells retain their protocol-specific requirements.

**[Frozen signature groups](research/mixed-bundle/)** · Both ProtocolBundle modes reproduce six signed transactions across eight verifier deployments. The original verifier remains responsible for signatures.

**Experimental research.** The eight v2 verifier builds cover both ML-DSA backends at 44, 65 and 87, plus Falcon-512 and Falcon-1024. The signed node study includes twelve confirmed spends. Do not use these artifacts to control funds.

**[0.40 Failure ABI experiment](research/failure-abi/)** · 78/78 paired verdicts and numeric exits agree, including 70 rejections. The default replay now enforces the same exits.

| Reference | Identity |
| --- | --- |
| Original project | [toastmanAu/ckb-mldsa-lock](https://github.com/toastmanAu/ckb-mldsa-lock) at [`7dc89c7f4d1e6c2f48116082e608f40358986c5c`](https://github.com/toastmanAu/ckb-mldsa-lock/tree/7dc89c7f4d1e6c2f48116082e608f40358986c5c) |
| Original authors | toastmanAu and Phill · [Full upstream history](https://github.com/toastmanAu/ckb-mldsa-lock/commits/7dc89c7f4d1e6c2f48116082e608f40358986c5c) |
| Upstream license | MIT declared in the selected contract Cargo manifests. No repository-wide LICENSE found |
| New implementation | [MIT](LICENSE) · [Attribution and scope](NOTICE.md) |
| Compiler | [CellScript `ff66ab05`](https://github.com/CellScript-Labs/CellScript/commit/ff66ab053e07440c522b0b68929be8cb2570d69d), Edition 2027, authoring v17 |

## Maintainer Invitation

This repository is an independent CellScript implementation of the original protocol, developed as part of the CellScript Grand Translation Programme.

We warmly invite the original authors and maintainers to claim this implementation, contribute to its development, or take over its long-term maintenance. Should the original team wish to adopt the project, we would be happy to arrange maintainer access, hand over maintenance responsibilities and, where mutually agreed, transfer the repository to their preferred GitHub organisation.

We would also be happy to continue supporting the implementation through improvements to CellScript, its compiler and associated developer tools.

Until such an arrangement is established, this repository remains an independent research implementation. It does not imply endorsement by or affiliation with the original protocol team.

## What runs today

[Witness handling and review](docs/WITNESS.md) · [Recorded layouts](docs/witness.json)

[ML-DSA-65 policy](policy/src/main.cell) · [Node receipts and replay](docs/SIGNED_NODE.md) · [Signed comparison](docs/POLICY.md) · [Initial predicate study](docs/EQUIVALENCE.md) · [Feedback](CELLSCRIPT_FEEDBACK.md)

The parent validates the selected envelope then delegates to the complete original Lock. The verifier remains a trusted external dependency. The [variant table](docs/POLICY.md) identifies every policy and binary. The [support crate](https://github.com/toastmanAu/key-vault-wasm/tree/5cc0c1e3cec71103dac9c5d0534ef3a693513803/crates/ckb-fips204-utils) is fetched at [utilities.rev](utilities.rev). The legacy ML-DSA Lock, wallet integration and existing deployment identities remain outside this experiment.

## Reproduce

On Linux x86-64, install Git, Bash, Rust via rustup, curl, xz, Clang, LLVM tools and standard build tools. The first run needs network access.

```bash
rustup toolchain install 1.97.1 --profile minimal
rustup toolchain install 1.92.0 --profile minimal --component llvm-tools-preview --target riscv64imac-unknown-none-elf
./scripts/check.sh
```

The script prepares pinned source dependencies locally and runs locked Cargo builds and tests. No sibling CellScript checkout is required. The build writes RISC-V ELF, metadata, lowering records and source maps to `target/artifacts` and passes all four to the independent checker. The replay writes `target/measurements.json` and checks it against the [recorded rows](docs/measurements.json). See [handover notes](docs/HANDOVER.md) before changing a pin.

The default check also replays the saved node spends and rejection controls in CKB-VM. Run `./scripts/node.sh` for fresh signatures and a disposable chain after following the [node setup](docs/SIGNED_NODE.md).
