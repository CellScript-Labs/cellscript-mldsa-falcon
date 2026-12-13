// SPDX-License-Identifier: MIT
import {strict as assert} from 'node:assert';
import {readFileSync, writeFileSync} from 'node:fs';
const cases={};
const read=suffix=>JSON.parse(readFileSync('target/policy'+suffix+'.json','utf8'));
let n=0, passed=0, delegated=0;
for (const suffix of ['','44','87','F44','F65','F87','512','1024']) {
  const result=read(suffix);
  cases['policy'+suffix]=result;
  const {pairs,missing_delegate:missing}=result;
  assert.equal(missing.before.exit,5);
  assert.equal(missing.after.exit,5);
  for (const {before,after,upstream} of pairs) {
    n++;
    assert.equal(before.exit,upstream.exit);
    assert.equal(after.exit,upstream.exit);
    if(after.exit===0)passed++;
    assert.equal(after.tx_bytes,before.tx_bytes);
    for(const key of ['tx_sha256','signing_digest','script_hash'])assert.notEqual(after[key],before[key]);
    assert.equal(after.generations.length,before.generations.length);
    const a=before.generations[0], b=after.generations[0];
    assert.equal(b.stack_bytes-a.stack_bytes,16);
    assert.equal(b.touched_bytes,a.touched_bytes);
    assert.equal(b.elf_bytes-a.elf_bytes,suffix==='512'?56:64);
    assert.equal(b.code_cell_shannons-a.code_cell_shannons,100000000*(b.elf_bytes-a.elf_bytes));
    if(after.generations.length===2) {
      delegated++;
      assert.equal(after.generations[1].sha256,upstream.generations[0].sha256);
      assert.equal(before.generations[1].sha256,upstream.generations[0].sha256);
    }
  }
}
assert.deepEqual([n,passed,delegated],[78,8,30]);
writeFileSync('target/measurements.json',JSON.stringify(cases,null,2)+'\n');
console.log('Matched 78 exit codes and eight missing verifier controls.');
