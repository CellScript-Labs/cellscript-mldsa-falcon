# Isolating the cost of a checked WitnessArgs guard

The [previous result](../fused-conditions/) showed nine higher total
cycle counts under Data2. Switching the parent code also changes the
message that the original verifier receives. To isolate the guard,
this [experiment](measure.patch) adds two sets of synthetic CKB-VM
states to the Data2 comparison. It uses [one compiler](compiler.rev),
eight original programs and the [checked helper](checked.cell).

Each synthetic pair installs a different parent at a fixed OutPoint,
capacity and Type identity in separate test contexts. Every executed
image must match the expected SHA-256. The two states cannot coexist
on one chain. The test verifies the same signed transaction bytes,
message, Script hash, witness hash and external execution trace in
both contexts. Distinct identities 0x45 and 0x61 exercise two sets
of messages. These states establish a cost comparison only. They
supply no deployment or upgrade evidence.

| 78 cases per series | Explicit cycles | Checked cycles | Difference |
| --- | ---: | ---: | ---: |
| Independent Data2 deployments | 204,556,224 | 204,556,610 | +386 |
| Fixed Type identity 0x45 | 204,559,137 | 204,558,711 | −426 |
| Fixed Type identity 0x61 | 204,551,757 | 204,551,331 | −426 |

All three series matched eight successes and seventy refusals against
the original programs. Thirty cases per series executed a verifier.
In every series the parent saved 114 instruction cycles, used the same
5,510 synchronous syscall cycles and saved 312 scheduling and loading
cycles. All eight parents shrank by 16 ELF bytes with unchanged
2,992-byte stack peaks and touched memory. All eight additional
Data2 missing-verifier controls kept exit 5. The nine higher Data2
totals all included higher verifier instruction costs. No fixed pair
increased the total, parent instructions, parent syscall cycles, stack
or touched memory.

The [source comparison](compile.mjs) preserves the mapped length
preflight, terminal decoder and subsequent size and flag guards.
Each artifact passed independent verification and the same failure ABI,
verifier declarations and selected effects. The checked arm uses 32
ProofPlan records against 33 with explicit guards.

From the repository root build the references using
`./scripts/reference.sh`, set `CELLC` to the absolute pinned compiler
path and run `research/checked-extent/replay.sh` with Node 22. Use a
clone containing the [source revision](source.rev). The script runs
the [checks](check.mjs) and compares all [observations](measurements.json)
byte for byte. The harness and its signer dependencies stay pinned by
the source revision. The ordinary Data2 observations reproduce the
earlier comparison and must not be counted as additional node evidence.
