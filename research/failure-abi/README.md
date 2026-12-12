# 0.40 Failure ABI trial · ML-DSA and Falcon policies

**78/78 verdicts and signed exit bytes match.** Of 70 rejected pairs, 22 matched the original exit on the control and 70 matched after the migration. These are observations for the archived inputs. Full protocol equivalence remains unproven.

Eight parent Locks check the parameter identifier (40), Lock length (43) and argument length (44). A canonical three-field WitnessArgs table gives the expected end of the Lock field before the bounded read. The full decoder and upstream verifier remain mandatory. Only the selected v2 profiles are covered.

This [opt-in source](source/) tests [CellScript #143](https://github.com/CellScript-Labs/CellScript/issues/143) against [the baseline](https://github.com/CellScript-Labs/cellscript-mldsa-falcon/tree/46d07ec8c647811e1e4bfbe868cd4b2f1e5a1c05). It retains the upstream reference `7dc89c7f4d1e6c2f48116082e608f40358986c5c`. New code is [MIT](../../LICENSE). See [attribution and authorship](../../NOTICE.md).

## Measurements

| Corpus | Arm | Accept | Reject | Accepted cycles | Rejected cycles | ELF B | Stack B | Touched B |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| policy | upstream | 1 | 9 | 10547199 | 21410444 | 86696 | 198096 | 786432 |
| policy | control | 1 | 9 | 10635854 | 21481965 | 5656 | 2944 | 16384 |
| policy | mapped | 1 | 9 | 10637393 | 21487633 | 5960 | 2992 | 16384 |
| policy44 | upstream | 1 | 9 | 6646474 | 13572080 | 82600 | 198096 | 782336 |
| policy44 | control | 1 | 9 | 6735246 | 13663146 | 5656 | 2944 | 16384 |
| policy44 | mapped | 1 | 9 | 6736615 | 13668222 | 5960 | 2992 | 16384 |
| policy87 | upstream | 1 | 9 | 17153189 | 34667502 | 90792 | 202240 | 827392 |
| policy87 | control | 1 | 9 | 17242054 | 34714998 | 5656 | 2944 | 16384 |
| policy87 | mapped | 1 | 9 | 17243450 | 34719858 | 5960 | 2992 | 16384 |
| policyF44 | upstream | 1 | 9 | 6138078 | 12592085 | 66216 | 282336 | 880640 |
| policyF44 | control | 1 | 9 | 6227539 | 12668636 | 5656 | 2944 | 16384 |
| policyF44 | mapped | 1 | 9 | 6227786 | 12673953 | 5960 | 2992 | 16384 |
| policyF65 | upstream | 1 | 9 | 9521259 | 19395557 | 66216 | 287984 | 888832 |
| policyF65 | control | 1 | 9 | 9610773 | 19460899 | 5656 | 2944 | 16384 |
| policyF65 | mapped | 1 | 9 | 9612096 | 19465802 | 5960 | 2992 | 16384 |
| policyF87 | upstream | 1 | 9 | 15104422 | 30598662 | 66216 | 345200 | 946176 |
| policyF87 | control | 1 | 9 | 15192543 | 30648730 | 5656 | 2944 | 16384 |
| policyF87 | mapped | 1 | 9 | 15194976 | 30654667 | 5960 | 2992 | 16384 |
| policy512 | upstream | 1 | 8 | 1344801 | 970370 | 62120 | 198032 | 765952 |
| policy512 | control | 1 | 8 | 1433198 | 1024935 | 5640 | 2944 | 16384 |
| policy512 | mapped | 1 | 8 | 1434493 | 1028729 | 5944 | 2992 | 16384 |
| policy1024 | upstream | 1 | 8 | 2289754 | 1334041 | 62120 | 198032 | 765952 |
| policy1024 | control | 1 | 8 | 2389543 | 1376980 | 5656 | 2944 | 16384 |
| policy1024 | mapped | 1 | 8 | 2389775 | 1380776 | 5960 | 2992 | 16384 |

Cycles sum the recorded CKB-VM group executions by outcome. ELF size, peak guest stack and maximum touched bytes describe the selected program. Touched pages are a memory proxy. Group cycles include executed dependencies. See the [control](control/), [candidate](candidate/) and [report](report.json) for per-input records, code-cell capacity in shannons, hashes and source sizes. The [locked project](../../Cargo.lock) fixes the VM dependencies. Deployment hashes and signatures may change between arms.

Each of the eight ELFs grows by 304 bytes and requires 48 additional peak stack bytes. Accepted costs include changed signatures and range from 232 to 2,433 additional cycles per profile. The selected cost comparison misses the [no-increase target](BUDGETS.md).

| Entry | Physical lines | Error identities | Failure records | All proofs | EffectFacts |
| --- | ---: | ---: | ---: | ---: | --- |
| policy | 29 → 42 | 3 | 9 | 22 → 33 | Unchanged |
| policy44 | 29 → 42 | 3 | 9 | 22 → 33 | Unchanged |
| policy87 | 29 → 42 | 3 | 9 | 22 → 33 | Unchanged |
| policyF44 | 29 → 42 | 3 | 9 | 22 → 33 | Unchanged |
| policyF65 | 29 → 42 | 3 | 9 | 22 → 33 | Unchanged |
| policyF87 | 29 → 42 | 3 | 9 | 22 → 33 | Unchanged |
| policy512 | 29 → 42 | 3 | 9 | 22 → 33 | Unchanged |
| policy1024 | 29 → 42 | 3 | 9 | 22 → 33 | Unchanged |

The compiler control `72c1bc7fa3f55c1218201bde1395682c7289fad6` and the development compiler `788968d6f1bdc04d3e7ba85af533309e0ecf8112` yielded byte-identical replay JSON for unannotated sources. The public baseline uses `1f465296582894c0269e890a6fd05c8f9fc1e1b8`. The mapped comparison includes extra protocol checks. It does not isolate the cost of a constant rejection instruction. Error identities belong to the module. A runtime failure may share an exit byte with a business error.

The [harness](harness.patch) runs the independent artifact checker against ELF, lowering record, source map and metadata. It compares the entry effect sets, error catalogue, proof counts and failure identities with the report and requires zero strict issues for the listed entries. EffectFacts retain context reads, lifecycle operations and process operations. First failure belongs to control flow. Only differential execution checks the observed upstream ordering.

## Where the successful cycles went

| Successful groups | Parent | Original verifier | Scheduler and loading | Total |
| --- | ---: | ---: | ---: | ---: |
| Control | 98517 | 68627364 | 740869 | 69466750 |
| Mapped | 109500 | 68625607 | 741477 | 69476584 |
| Change | 10983 | -1757 | 608 | 9834 |

These are sums over eight accepted groups. The [control trace](control/cycles.jsonl) and [mapped trace](candidate/cycles.jsonl) retain generation numbers, program hashes, instruction cycles and synchronous syscall charges. Every observed total, including rejection and missing-delegate controls, reconciles to the corresponding group execution. Generation 0 is the policy parent. Generation 1 is the pinned verifier following EXEC. The scheduler and loader column is the residual after attributing instruction and synchronous syscall cycles. Changed deployment hashes affect signing digests. This split locates work without assigning a cause to every difference.

Run `research/failure-abi/cost.sh /path/to/trial` for each trial directory printed by the replay commands. It applies [trace collection](cost.patch) to the isolated harness, reruns the tests, restores the harness and compares its output with the saved measurements.

## Signed node execution

Three fresh chains cover RustCrypto ML-DSA, fips204 ML-DSA and Falcon. Each has seven paired negative checks. The parent cannot remap the result of EXEC. The Rust or mixed C verifier retains its original behavior.

[signed-falcon.json](signed-falcon.json) · [signed-fips204.json](signed-fips204.json) · [signed.json](signed.json)

The [node checks](node.patch) use a disposable CKB 0.207.0 chain at [the pinned revision](../../node/ckb.rev). They compare the failing group and signed exit. These counts stay outside the VM sample totals. Each implementation has its own deployment identity. No production deployment is implied.

## Reproduce

Use a full clone including [the baseline commit](baseline.rev) with the [project prerequisites](../../README.md). The public workflow runs the historical program and [archive checks](../../tests/failure_abi_evidence.rs). The following commands also require clean local compiler checkouts. The development revisions were unpublished at measurement time. Use the pins in the report for exact reproduction. A newer checkout is a regression experiment and may fail the byte comparisons.

```sh
research/failure-abi/replay.sh /path/to/control --control
research/failure-abi/replay.sh /path/to/development --candidate
CKB_BIN=/path/to/ckb research/failure-abi/replay.sh /path/to/development --live
```

Each invocation extracts the recorded translation commit under `target/`, applies a checked patch and builds with a separate Cargo target. The control compares the unannotated measurements. The candidate also checks saved node receipts. The live mode collects and verifies new receipts using the mapped programs. Preserve the reported files before cleaning that trial directory.
