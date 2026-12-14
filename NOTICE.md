# Attribution

The [typed signature study](research/checked-bytes-v17/) vendors the [CellScript checked byte module](https://github.com/CellScript-Labs/CellScript/blob/6be3f6bd7294ede774f9981bbe16795672f989e9/examples/checked-bytes/checked.cell) under the [CellScript MIT notice](licenses/CellScript-MIT).

The new code in this repository is licensed under [MIT](LICENSE). Existing works and external dependencies retain their own notices and terms.

ML-DSA and Falcon Locks is the work of toastmanAu and Phill. See [the reference tree](https://github.com/toastmanAu/ckb-mldsa-lock/tree/7dc89c7f4d1e6c2f48116082e608f40358986c5c) and the [author history](https://github.com/toastmanAu/ckb-mldsa-lock/commits/7dc89c7f4d1e6c2f48116082e608f40358986c5c). MIT declared in the selected contract Cargo manifests. No repository-wide LICENSE found.

The test harness imports the pinned compiler's measurement and memory observer code under the [CellScript Core Team MIT notice](licenses/CellScript-MIT). The experiment does not redistribute the upstream contract source or binaries.

The upstream has C and Rust ML-DSA variants plus an external Falcon verifier. Its Falcon manifest refers to a sibling key-vault-wasm path. The sibling is [toastmanAu/key-vault-wasm at 5cc0c1e](https://github.com/toastmanAu/key-vault-wasm/tree/5cc0c1e3cec71103dac9c5d0534ef3a693513803). It includes the MIT-licensed ckb-fips204-utils crate. See the [upstream notice](licenses/key-vault-wasm-MIT), copyright 2025 Tea2x. The experiment uses Thomas Pornin’s fn-dsa libraries for Falcon and the RustCrypto and fips204 libraries for ML-DSA.

The disposable CKB integration harness adapts MIT-licensed helpers from the CellScript-Labs [Fiber](https://github.com/CellScript-Labs/cellscript-fiber) and [Spore](https://github.com/CellScript-Labs/cellscript-spore) studies. It retains the programme's [MIT notice](LICENSE).
