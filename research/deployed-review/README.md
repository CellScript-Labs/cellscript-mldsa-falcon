# Resolve the deployed ML-DSA and Falcon policy before wallet review

The [compiler](compiler.rev) and [driver](fixtures.rev) produced
3 new local CKB 0.207.0 deployments, 12 signed spends and
42 expected refusals. [VM replay](receipts/) rechecks the archived
transactions. Both SDK modes produced the same [18 signer records](review.json).
Each group uses its actual resolved input even when two owners share
a transaction. The group starting at input zero also covers input two.

Two providers use identical ML-DSA payload widths. Selecting a policy from its seal length would lose the provider binding.

The [wallet check](deployment.patch) selects the SDK by the first
resolved Lock's data2 hash. For a translated group it requires the
independently built ELF, its SHA-256 and the specific verifier from the
runtime manifest. Both code dependencies must refer to the recorded
deployment. For an upstream group the original verifier is the Lock.
Its corresponding generated SDK is an interoperability check only.
Every translated policy must occur on the translated arm.

The harness rejects a substituted verifier OutPoint and the wrong
deployment arm. It compares digests, ordered coverage descriptors,
packed hashes, groups, omissions and lengths with the Rust review.
Changing a seal preserves the digest but changes the packed hash.
Changing the resolved data changes the digest. Substituting a previous
OutPoint fails. Signature verification remains external. The VM replay
establishes the actual group results for these transactions.

## Reproduce

Use the pinned Rust toolchain, Node 22.18 or later and a full checkout.
Build cellc at the compiler pin. Prepare the reference programs as
described in the [signed study](../authoring-v16/signed/).

```sh
export CELLC=/absolute/path/to/cellc
research/deployed-review/replay.sh /path/to/CellScript
```

Set REFERENCE_DIR to reuse a directory of original ELF files and
COVERAGE_CACHE to select a build directory. Set CKB_BIN to the pinned
local executable and append `--fresh` to retain a new set of receipts
and a new wallet review in a separate directory.
