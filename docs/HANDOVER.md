# Maintaining ML-DSA and Falcon Locks

1. Start from a clean clone. Run `./scripts/check.sh` at the repository root and retain the selected commit, Rust and LLVM versions, and test output. The compiler is fetched at [compiler.rev](../compiler.rev). The reference protocol is recorded in [upstream.rev](../upstream.rev).
2. For a change in reference behavior, inspect [the original entry](https://github.com/toastmanAu/ckb-mldsa-lock/blob/7dc89c7f4d1e6c2f48116082e608f40358986c5c/contracts/mldsa-lock-v2-rust/src/entry.rs), its callers, serialization and linked dependencies. Record the new provenance separately. Keep the old commit and fixtures reachable. Rebuild the original and reproduce prior verdicts before attributing a delta to the compiler.
3. Review the generated metadata, EffectFacts, proof obligations, ELF hash and deployment identities. Put protocol improvements on a distinct change path with their own acceptance cases. Never silently regenerate expected results to pass CI.
4. Before any migration, check the exact deployed Lock and Type identities, data encoding, argument lengths, witness fields, code dependencies and live Cell selection. Require both Developer and Architect acceptance and signed transactions on a pinned local CKB node. Neither mainnet deployment nor replacement is authorized here.
5. Keep [feedback](../CELLSCRIPT_FEEDBACK.md), [evidence](EQUIVALENCE.md), original notices, author history and unresolved items with the repository. Any access grant, transfer or change in long-term ownership requires authorization from both parties.

## Composition to validate

Keep one deployment identity per accepted parameter profile. The final signing path must bind each witness to that identity and preserve the distinct digest domains of the two signature families.

This is a design constraint for future ProtocolBundle and Recipe replay. No signed bundle or cross-protocol composition is claimed.

## Signed transactions

Run the [saved and fresh node checks](SIGNED_NODE.md) before a handover. Keep the binary digest, genesis, resolved deployment outputs, code hashes, raw signatures and rejection records together. The code Cells in the saved setup are reconstructed from the exact local builds. A change to either stage changes the signing domain through the resolved inputs or transaction hash. Re-sign with disposable test keys after any such change and retain the old results separately.
