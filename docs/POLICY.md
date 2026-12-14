# Eight signed v2 Lock profiles

Each profile pins a distinct upstream code hash. Its CellScript parent checks argument size and header, the parameter flag, the exact WitnessArgs.lock size and the signed flag. It searches CellDeps by data hash, uses a declared trusted EXEC and fails if control returns. The original verifier rechecks the entire policy, public-key commitment, transcript and signature. The new Lock has a different deployment identity and requires one more code dependency. No cryptographic primitive has been ported to CellScript.

## Build identities and ABI

| Policy | Args / witness flag | Lock field bytes | Rust ELF bytes | Parent ELF bytes | Paired cases |
| --- | ---: | ---: | ---: | ---: | ---: |
| [RustCrypto 44](../policy44/src/main.cell) | 120 / 121 | 3,733 | 82,600 | 6,088 | [10](policy44.json) |
| [RustCrypto 65](../policy/src/main.cell) | 122 / 123 | 5,262 | 86,696 | 6,088 | [10](policy.json) |
| [RustCrypto 87](../policy87/src/main.cell) | 124 / 125 | 7,220 | 90,792 | 6,088 | [10](policy87.json) |
| [fips204 44](../policyF44/src/main.cell) | 120 / 121 | 3,733 | 66,216 | 6,088 | [10](policyF44.json) |
| [fips204 65](../policyF65/src/main.cell) | 122 / 123 | 5,262 | 66,216 | 6,088 | [10](policyF65.json) |
| [fips204 87](../policyF87/src/main.cell) | 124 / 125 | 7,220 | 66,216 | 6,088 | [10](policyF87.json) |
| [Falcon 512](../policy512/src/main.cell) | 126 / 127 | 1,564 | 62,120 | 6,072 | [9](policy512.json) |
| [Falcon 1024](../policy1024/src/main.cell) | 128 / 129 | 3,074 | 62,120 | 6,088 | [9](policy1024.json) |

All arguments have 37 bytes. The single-key prefix `80 01 01 01` precedes the unsigned parameter flag and a personalized BLAKE2b-256 public-key hash. Each first Lock field contains a signed flag, a public key and a signature. The ML-DSA public keys have 1,312, 1,952 and 2,592 bytes. Falcon uses 897 and 1,793 bytes. The [reference tree](https://github.com/toastmanAu/ckb-mldsa-lock/tree/7dc89c7f4d1e6c2f48116082e608f40358986c5c/contracts) provides three standalone v2 crates. The legacy Lock is outside this study.

The [build](../scripts/reference.sh) uses Rust 1.92.0, the RISC-V target, the per-crate release settings and explicit path remapping. These are reproducible research rebuilds. No deployed binary identity is assumed.

The [initial CI run](https://github.com/CellScript-Labs/cellscript-mldsa-falcon/actions/runs/48976650843) exposed path-dependent code hashes. The sibling utility is outside the Cargo workspace. Remapping source paths alone left different crate identifiers in the build. The [first correction](https://github.com/CellScript-Labs/cellscript-mldsa-falcon/commit/31edb68aecbd4c6519ea1c9a10fbc72e40187deb) matched two paths and failed on a third. Cargo supplied different identifiers for both intermediate libraries as well. Adding another metadata flag retained the first one. The [rustc wrapper](../scripts/reference-rustc) now replaces the single flag for the utility, both intermediate libraries and their five dependent targets using the respective lockfile digests. It rejects an unexpected flag layout. All eight ELF files matched byte for byte across four separate build roots. Four identities changed from 31edb68. We pinned the two new Falcon hashes and both fips204-44 and fips204-87 hashes, rebuilt the parents and signed fresh transactions. The verifier hash checks still apply to every profile.

- The [RustCrypto lockfile](../locks/mldsa65.lock) applies to all three feature selections of `mldsa-lock-v2-rust`. Each invocation enables exactly one parameter set. The experiment keeps ckb-std, ckb-gen-types and ckb-hash at 1.1.0 and RustCrypto signatures at 66473ec. Newer resolutions required Rust 1.95 or later and hit LLVM AtomicLoadAdd instruction selection with `-a` on Rust 1.95 and 1.97.1.
- The [fips204](../locks/fips204.lock) and [Falcon](../locks/falcon.lock) builds use ckb-std 0.17.2. Their manifests refer to a sibling source directory. The branch named in the upstream README is available on [the author's fork at 5cc0c1e](https://github.com/toastmanAu/key-vault-wasm/tree/5cc0c1e3cec71103dac9c5d0534ef3a693513803/crates/ckb-fips204-utils). This is the experiment's explicit support pin. The bootstrap recreates the layout under `.deps` without patching either upstream. [Zig 0.14.1](../scripts/zig.sh) compiles the C library required by ckb-std. The [wrapper](../scripts/riscv-clang) translates target flags. Stable Rust uses the installed target libraries instead of the upstream nightly build-std setting.

The [shared layout package](../layout/src/main.cell) checks the complete 37-byte argument field before reading the five-byte header. The [policy](../policy/src/main.cell) distinguishes an invalid prefix (44), an invalid parameter (40) and an invalid declared Lock extent (43). The bounded decoder still checks the encoding. These exits cover the tested layouts.

## Signing and migration

The [fixture signers](../src/signers.rs) share the on-chain parameter IDs. ML-DSA uses `ckb-mldsa-sct` for key commitments and `ckb-mldsa-msg` for messages. RustCrypto signs the digest with context `CKB-MLDSA-LOCK`. The other implementation constructs `00 || context_length || context || digest`, then uses the fips204 API with an empty context. All three public keys agree when both libraries derive them from the same fixture seed. Each of the six `OtherBackend` controls supplies the other backend's signature over the receiving transaction's digest. Both the original and translated Locks reject with exit 46 in every direction. Wallets need the verifier identity as well as the parameter flag.

Falcon uses `ckb-falcon-sct` and `ckb-falcon-msg`. It signs the digest with fn-dsa 0.3.0, `DOMAIN_NONE` and `HASH_ID_RAW`. The test signs with disposable fixture keys and deterministic randomness for repeatability. It makes no claim about a production wallet, key derivation or conformance to later revisions of the algorithm.

## Measured Script groups

Run `./scripts/check.sh` with the [README tools](../README.md). The [test](../tests/support/signed.rs) constructs one input, one equivalent output and one WitnessArgs with both optional type fields absent. Each side commits to its own transaction hash, resolved input Cell, length-prefixed data and two empty optional fields. The script identity and extra 37-byte CellDep change the digest. Each arm is signed independently. The [current profile](policy.json) binds each observation to the measured program hashes.

Whole-transaction verification and the selected Lock measurement use a 3.5 billion cycle ceiling. The table compares the original to the parent plus original. Each row contains one success. Rejection totals cover nine ML-DSA cases or eight Falcon cases. All eight missing-verifier controls are separate. Memory values show the maximum for the upstream generation in bytes. Observed maxima match when delegated. The parent adds a separate generation with a maximum stack displacement of 3,056 bytes and 16,384 touched bytes. See [measurement definitions](EQUIVALENCE.md).

| Profile | Signed cycles | Rejected cycles, sum | Peak stack | Peak touched |
| --- | ---: | ---: | ---: | ---: |
| RustCrypto 44 | 6,646,474 → 6,736,706 | 13,572,080 → 13,671,350 | 198,096 | 782,336 |
| RustCrypto 65 | 10,547,199 → 10,637,948 | 21,410,444 → 21,490,902 | 198,096 | 786,432 |
| RustCrypto 87 | 17,153,189 → 17,243,993 | 34,667,502 → 34,723,084 | 202,240 | 827,392 |
| fips204 44 | 6,138,078 → 6,228,479 | 12,592,085 → 12,677,456 | 282,336 | 880,640 |
| fips204 65 | 9,521,259 → 9,612,072 | 19,395,557 → 19,470,121 | 287,984 | 888,832 |
| fips204 87 | 15,104,422 → 15,193,789 | 30,598,662 → 30,657,004 | 345,200 | 946,176 |
| Falcon 512 | 1,344,801 → 1,434,136 | 970,370 → 1,031,402 | 198,032 | 765,952 |
| Falcon 1024 | 2,289,754 → 2,381,705 | 1,334,041 → 1,383,449 | 198,032 | 765,952 |

All 78 accept/reject outcomes agree, including eight successful signatures. All 70 rejection codes agree. The eight missing-dependency checks return 5. Adding the parent requires its ELF length plus 61 CKB under the measurement layout with a 20-byte Lock argument and no Type. The verifier remains fully deployed. Each profile produced 30 ProofPlan records with zero strict findings. The harness checks each generation's ELF digest, the metadata verifier hash and `compiler_proves_internal_semantics = false`. These measurements include differences in signed messages and verifier work. See the [separate live node trial](SIGNED_NODE.md) for multiple groups, witness extensions and transaction-level cycles.
