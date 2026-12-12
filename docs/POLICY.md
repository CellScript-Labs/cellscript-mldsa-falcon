# Signed Lock comparison

The [CellScript Lock](../policy/src/main.cell) checks the supported policy and locates the [original Lock](https://github.com/toastmanAu/ckb-mldsa-lock/blob/7dc89c7f4d1e6c2f48116082e608f40358986c5c/contracts/mldsa-lock-v2-rust/src/entry.rs) by its CKB data hash. It uses the trusted EXEC binding in [Cell.toml](../policy/Cell.toml). The original ELF executes all its checks again including public key binding, transcript generation and signature verification. This design measures the overhead of an additional policy check. The cryptographic implementation remains external. No reduction in verifier cost is assumed.

The variant here is ML-DSA-65 v2 RustCrypto. The 37-byte Script Args encode the single-key header, flag 122 and a personalized public key hash. The 5,262-byte WitnessArgs.lock begins with flag 123 followed by a 1,952-byte key and 3,309-byte signature. The RustCrypto API receives the digest and context `CKB-MLDSA-LOCK`. Preserve this distinction when comparing the separate fips204 variant.

The [reference build](../scripts/reference.sh) uses Rust 1.92.0 with the release and RISC-V flags from this variant. The original lacks a Cargo lockfile. The [experiment lock](../locks/mldsa65.lock) pins ckb-std, ckb-gen-types and ckb-hash at 1.1.0 and RustCrypto signatures at 66473ec. Resolving to ckb-gen-types 1.1.2 and ckb-hash 1.1.1 required Rust 1.95 or later. Rust 1.95.0 and 1.97.1 both stopped in LLVM instruction selection for AtomicLoadAdd in bytes with those dependencies and the target's -a flag. This is a Rust build compatibility observation. The reference source and the upstream target feature policy remain intact.

## Measurement

Run `./scripts/check.sh` with the [README tools](../README.md). The [test](../tests/support/signed.rs) constructs one resolved input, one equivalent output and one WitnessArgs. Signing uses public deterministic test seeds. Each side commits to its own transaction hash, serialized input Cell, length-prefixed data and two empty optional witness fields. Changing the Lock hash and adding one 37-byte CellDep changes the digest. The harness signs each side independently.

Whole-transaction Script verification and selected Lock measurements use a 3.5 billion cycle ceiling. The test checks program digests for each VM generation, the verifier hash in metadata and `compiler_proves_internal_semantics = false`. There is an additional missing-verifier control. See [all rows](policy.json) and [host and memory definitions](EQUIVALENCE.md). Stack and touched pages are per generation. The separately deployed verifier retains its full code capacity. The new parent uses an additional code Cell.

One signature succeeded and eight cases were rejected on both sides. The invalid signature and changed public key hash reached the original verifier with codes 46 and 45. The other six cases stopped in the policy. Their exit codes differ. Twenty parent ProofPlan records had zero strict findings.

| Implementation | Code bytes | Code Cell CKB | Signed cycles | Reject cycles, sum | Peak stack bytes | Peak touched bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Rust verifier | 86696 | 86757 | 10547199 | 10863994 | 198096 | 786432 |
| Added parent | 5656 | 5717 | | | 2944 | 16384 |
| Both stages | 92352 | 92474 | 10635854 | 10847019 | | |

The signed case added 88,655 cycles (0.84%). The verifier retained the same observed peak stack and touched memory when delegated.

The other ML-DSA variants and Falcon currently have framing evidence only. The Falcon path depends on a separate key-vault-wasm source tree. This replay covers local Script execution. Neither signed node inclusion nor Developer and Architect composition acceptance has been established.
