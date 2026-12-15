# Ordered guest reads for ML-DSA and Falcon

This is scoped interoperability evidence for [CellScript #145](https://github.com/CellScript-Labs/CellScript/issues/145).
The [driver](driver.rev) and its [application revision](../checked-v17/translation.rev)
fix the existing producers, deployments and transactions. [compiler.rev](compiler.rev)
selects the Authoring v17 compiler used to rebuild the policies, the generated
wallets and the independent checker. The observer lives in the receipt test.
All on-chain binaries must still match [programs.sha256](../checked-v17/programs.sha256).

## Evidence

The [node receipts](receipts/) cover ML-DSA-44, -65 and -87 with each of
two implementations, plus Falcon-512 and -1024. Three local deployments
exercise both the original Lock and the CellScript policy followed by the
same external verifier. Each side spends a transaction with two Lock
groups at input indices [0, 2] and [1], then a transaction with one group.
The direct and translated transactions have different identities. Each
comparison uses one exact packed transaction throughout.

The [summary](receipts/summary.json) counts 12 confirmed spends, 18 accepted
groups and 42 rejected controls. Six missing seals stop before complete
message delivery. The translated policies stop before exec in those three
cases. The other 54 rows include a complete message. The archived
[earlier transactions](../checked-v17/receipts/) exercise the same checks
separately. Replaying a receipt does not create another confirmed spend.

- [guest.jsonl](receipts/guest.jsonl) separates the expected verifier and
  its deployment outpoint from actual verifier execution. It also records
  the group, packed transaction, message and policy commitments, cycles,
  exit and ordered event commitment. The signed field always refers to the
  original approval. A null digest means the reads did not deliver the full
  message. A missing seal has no reconstructed policy hash.
- [chunks.jsonl](receipts/chunks.jsonl) lists the ordered updates, including
  source and coordinate, framing, width and payload commitment. It joins
  each guest row by position, packed hash and Lock hash. Empty updates
  indicate early rejection. The observer captures all reads, including
  duplicates, skipped witnesses and the end of each source.
- [coverage.jsonl](receipts/coverage.jsonl) and [verified.json](receipts/verified.json)
  bind the independent checker and both generated TypeScript wallets to
  the accepted transactions. The driver compares each wallet result, the
  signer message, the checker result and the replayed guest bytes. It
  verifies each group's cycles against an unobserved execution and the
  accepted sum against the node receipt.

## What is checked

[guest.rs](guest.rs) delegates syscalls to the locked CKB script scheduler,
then reads back the actual returned length, status and guest memory.
The assertion for exec includes the dep index, source, placement, bounds,
argument count and argument bytes. It requires a unique verifier data hash.
The observer requires the exact read schedule of these deployed programs,
including short reads and missing indices. It reconstructs MessageAll from
the delivered bytes, comparing every update with the independent checker.
Input data, the encoded optional input and output types, later group
witnesses and extras have explicit little-endian length frames.

A changed signature must preserve the message and fail verification. A
changed output, continuation or extra witness must change the message and
fail. An absent Lock must retain its format error. The challenge cases
independently damage the observed order, end, source, bytes, reported
length and offset. Exec cases also change the target and argument. The
authority check uses the public key in the seal and the separate
`ckb-mldsa-sct` or `ckb-falcon-sct` domain. The signed message uses
`ckb-mldsa-msg` or `ckb-falcon-msg`. The same observer supports a
separately pinned SLH-DSA experiment.

The trace describes bytes delivered by the VM. Internal hash-state writes
inside the external programs are outside this observation. Real signature
checks, deployed verifier identities and rejection controls remain required.
The bounded fixtures use direct Code deps, Data2 Locks and at most one
32 KiB streaming buffer per resolved item. No production equivalence,
general verifier correctness or deployment approval is claimed.

## Replay

Use a full clone with the pinned Rust toolchains, Node 22, GNU patch and
sha256sum. Build the reference programs with [reference.sh](../../scripts/reference.sh)
or set `REFERENCE_DIR` to their absolute directory. Set `CELLSCRIPT_REPO`
to a clean absolute checkout at [compiler.rev](compiler.rev) and `CELLC`
to its absolute native compiler path. Build it there with
`cargo build --locked -p cellscript --bin cellc`.

Run `./research/guest-reads-v17/replay.sh` from this repository. It checks
the stored hashes and reproduces all five result files byte for byte. Use
`--archive` for the older checked-v17 receipts. For `--fresh`, set
`CKB_REPO` to an absolute checkout at [node/ckb.rev](../../node/ckb.rev)
and `CKB_BIN` to the corresponding integration binary. Fresh keys and local
chain identities vary. The driver checks structural results and prints
the new results directory without replacing pinned receipts.

Set `SAVE_TRACES=1` to write the expanded event commitments locally.
Each read contains the syscall number, source in hex, index, field,
offset, requested and reported lengths, status and CKB hash of delivered
bytes. Unused coordinates are zero. Exec has its own tuple of call number,
index, source, placement, bounds, argument count and hex argument.
Debug has only the syscall number. The trace hash commits to the compact
JSON event array with the ordinary CKB hash.
