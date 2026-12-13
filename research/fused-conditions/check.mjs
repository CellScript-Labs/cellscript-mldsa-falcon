// SPDX-License-Identifier: MIT
import {strict as assert} from 'node:assert';
import {readFileSync, writeFileSync} from 'node:fs';
const cases={};
const read=suffix=>JSON.parse(readFileSync('target/policy'+suffix+'.json','utf8'));
let n=0, passed=0, delegated=0, lower=0, higher=0;
const totals = {before: Array(6).fill(0), after: Array(6).fill(0)};
function costs(run) {
  const [parent, child] = run.generations;
  assert(run.generations.length === 1 || run.generations.length === 2);
  const parts = [run.scheduler_and_loading, parent.instruction_cycles,
    parent.syscall_cycles, child?.instruction_cycles ?? 0, child?.syscall_cycles ?? 0];
  assert(parts.every(piece => Number.isSafeInteger(piece) && piece >= 0));
  assert.equal(parts.reduce((sum, piece) => sum + piece, 0), run.group_cycles);
  return [run.group_cycles, ...parts];
}
for (const suffix of ['','44','87','F44','F65','F87','512','1024']) {
  const result=read(suffix);
  cases['policy'+suffix]=result;
  const {pairs,missing_delegate:missing}=result;
  costs(missing.before);
  costs(missing.after);
  assert.equal(missing.before.exit,5);
  assert.equal(missing.after.exit,5);
  for (const {before,after,upstream} of pairs) {
    n++;
    costs(upstream);
    const left = costs(before), right = costs(after);
    for (const [i, value] of left.entries()) {
      totals.before[i] += value;
      totals.after[i] += right[i];
      if (i !== 0 && i !== 4) assert(right[i] <= value);
    }
    if (right[0] > left[0]) {
      assert(right[4] > left[4]);
      higher++;
    }
    if (right[0] < left[0]) lower++;
    assert.equal(before.exit,upstream.exit);
    assert.equal(after.exit,upstream.exit);
    if(after.exit===0)passed++;
    assert.equal(after.tx_bytes,before.tx_bytes);
    for(const key of ['tx_sha256','signing_digest','script_hash'])assert.notEqual(after[key],before[key]);
    assert.equal(after.generations.length,before.generations.length);
    const a=before.generations[0], b=after.generations[0];
    assert(b.instructions <= a.instructions);
    assert(b.instruction_cycles <= a.instruction_cycles);
    assert.equal(b.syscall_cycles, a.syscall_cycles);
    assert.deepEqual(b.syscalls, a.syscalls);
    assert.equal(b.stack_bytes,a.stack_bytes);
    assert.equal(b.touched_bytes,a.touched_bytes);
    assert.equal(b.elf_bytes-a.elf_bytes,-16);
    assert.equal(b.code_cell_shannons-a.code_cell_shannons,100000000*(b.elf_bytes-a.elf_bytes));
    if(after.generations.length===2) {
      delegated++;
      assert.equal(after.generations[1].sha256,upstream.generations[0].sha256);
      assert.equal(before.generations[1].sha256,upstream.generations[0].sha256);
    }
  }
}
assert.deepEqual([n,passed,delegated],[78,8,30]);
assert.deepEqual([lower, higher], [69, 9]);
assert.deepEqual(totals.before, [204556224,2854268,584583,5510,200993899,117964]);
assert.deepEqual(totals.after, [204556610,2853956,584469,5510,200994711,117964]);
console.log(totals);
writeFileSync('target/measurements.json',JSON.stringify(cases,null,2)+'\n');
console.log('Matched 78 exit codes and eight missing verifier controls.');
