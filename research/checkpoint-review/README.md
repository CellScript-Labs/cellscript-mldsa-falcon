# Recovering ML-DSA and Falcon approvals in signing session v6

This [experiment](checkpoint.patch) applies the [checkpoint API](https://github.com/CellScript-Labs/CellScript/blob/6829f158a4045d6fe302a36e22180d280b538465/docs/CELLSCRIPT_SIGNING_TRANSCRIPT.md#resuming-a-session)
to the [resolved Lock study](../resolved-session/). It retains the
original signing route and all [pinned programs](../authoring-v16/signed/programs.sha256).
The translated route saves a checkpoint after each approved Lock group.

On rotation, inputs 0 and 2 form one group and input 1 forms another.
Both signers can respond immediately. After the first response, the
second writer remains ready. The next checkpoint awaits final verification.
The return transaction has one group.

The Rust driver restores each checkpoint on a fresh preparation. It
rejects rollback to the previous file and reuse of the previous commitment.
It repeats the submissions in reverse order. With two groups the order
changes the checkpoint commitment while preserving the exact final bytes.
The generated SDK reconstructs each intermediate candidate by restoring
zero placeholders only in pending Lock fields. It checks the packed hash,
writer states, coverage and digest in both assurance modes.

## Measurements

On CKB 0.207.0 the two routes together committed 12 spends and rejected
42 controls. The SDKs reproduced 18 requests. The last column gives
the compact JSON size after each submission. Both modes agreed.

| Deployment | Step | Original cycles | Translated cycles | Difference | Checkpoint bytes |
| --- | --- | ---: | ---: | ---: | ---: |
| [ML-DSA, RustCrypto](receipts/signed.json) | [Rotation](receipts/signed-step-0-sessions.json) | 18,660,541 | 18,842,212 | +181,671 | 7,784 → 18,408 |
| [ML-DSA, RustCrypto](receipts/signed.json) | [Return](receipts/signed-step-1-sessions.json) | 17,290,674 | 17,380,354 | +89,680 | 14,758 |
| [ML-DSA, FIPS 204](receipts/signed-fips204.json) | [Rotation](receipts/signed-fips204-step-0-sessions.json) | 19,157,177 | 19,340,986 | +183,809 | 7,784 → 18,408 |
| [ML-DSA, FIPS 204](receipts/signed-fips204.json) | [Return](receipts/signed-fips204-step-1-sessions.json) | 15,303,835 | 15,391,526 | +87,691 | 14,758 |
| [Falcon](receipts/signed-falcon.json) | [Rotation](receipts/signed-falcon-step-0-sessions.json) | 5,640,984 | 5,831,905 | +190,921 | 3,446 → 9,694 |
| [Falcon](receipts/signed-falcon.json) | [Return](receipts/signed-falcon-step-1-sessions.json) | 1,544,738 | 1,633,246 | +88,508 | 3,446 |

Every measured translation here cost more cycles. Deployment identities,
inputs and signatures differ. The totals include external verification.
The host saves and checks the checkpoint outside the VM. These samples
cannot isolate its CPU time or predict a fixed cycle difference.

The [receipts](receipts/receipts.sha256) include public transaction proofs
and progress observations. The driver retains the latest checkpoint
commitment in memory. A persistent wallet must protect that value
independently across restarts. The final application verifier and all
active Script groups still have to approve the transaction.

## Reproduction

Use the [upstream build prerequisites](../../README.md), Rust 1.97.1,
Node 22.18 or newer, and full histories for the [driver](driver.rev),
[compiler](compiler.rev) and [SDK](../mixed-bundle/sdk.rev).
Build cellc at the compiler pin. Run from the repository root.

```sh
./scripts/reference.sh
export CELLC=/path/to/CellScript/target/debug/cellc
research/checkpoint-review/replay.sh /path/to/CellScript /path/to/ckb-sdk-rust
```

The replay verifies the receipt hashes, reruns the VM and rebuilds the
SDKs. To deploy fresh local instances run `./scripts/prepare.sh --node`,
point `CKB_BIN` at the [pinned executable](../../node/ckb.rev) and
append `--fresh` to the replay command. Output goes to a fresh folder
under `SESSION_CACHE` or `target/checkpoint-review`.
