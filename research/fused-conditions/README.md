# Cost of a checked lock extent after branch fusion

This repeats [the lock extent study](../lock-extent/README.md) with both
arms built by [one compiler](compiler.rev). The baseline keeps the hand
written short header and end offset checks. The candidate calls
`lock_end_matches` on the same group input. Both still call
`witness::bounded_lock`, check the decoded length and use the same mapped
failure codes. A guard failure returns 43. The bounded decoder keeps
its own terminal failures.

## Reproduce

Use a clone containing [the source revision](source.rev). Prepare the
root dependencies and build the eight reference ELFs with
`./scripts/reference.sh`. Build `cellc` at the revision in this directory
in a separate compiler checkout. Set `CELLC` to the absolute binary
path and run `research/fused-conditions/replay.sh` from the repository
root with Node 22. The [source transform](../lock-extent/compile.mjs)
independently checks both builds of all eight policies. The
[instrumented VM test](measure.patch) records execution by generation.
The [checks](check.mjs) reconcile each group total, compare the two
arms against upstream outcomes and require an exact replay of
[the results](measurements.json).

## Results

Eight acceptances and 70 refusals matched upstream. Both policy arms
also returned 5 on each of eight missing verifier controls. The following
totals exclude those controls. Thirty cases executed the pinned child.
The parent executed 98,503 instructions with explicit guards and 98,465
with the checked helper. Its syscall counts, synchronous syscall cost,
touched pages and stack depth matched in every pair. Peak parent stack
was 2,992 bytes. Each parent ELF shrank by 16 bytes, saving 1,600,000,000
shannons of occupied code capacity under the same Cell layout.

| Cycles over 78 cases | Explicit | Checked | Change |
| --- | ---: | ---: | ---: |
| Parent instructions | 584,583 | 584,469 | −114 |
| Parent synchronous syscalls | 5,510 | 5,510 | 0 |
| Scheduling and loading | 2,854,268 | 2,853,956 | −312 |
| Child instructions | 200,993,899 | 200,994,711 | +812 |
| Child synchronous syscalls | 117,964 | 117,964 | 0 |
| Entire group | 204,556,224 | 204,556,610 | +386 |

The group ran cheaper in 69 cases and cost more in nine. All increases
occurred inside the external verifier. The verifier bytes stayed fixed.
A new policy identity changes the Script hash, transaction hash and
signing digest. Re-signing keeps transaction lengths equal but changes
the verifier inputs. This comparison isolates the parent costs and
leaves the end-to-end increase visible. The node receipts at earlier
pins remain separate evidence.
