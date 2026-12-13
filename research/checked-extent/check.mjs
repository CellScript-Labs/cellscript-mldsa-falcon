// SPDX-License-Identifier: MIT
import {strict as assert} from 'node:assert'
import {readFileSync,writeFileSync} from 'node:fs'
const out={}
const totals={cases:0,signed:0,delegated:0,changed:0,higher:0,fixed:0}
const fields=['group_cycles','scheduler_and_loading','instructions','instruction_cycles','syscall_cycles']
const stats=()=>Object.fromEntries(fields.map(k=>[k,[0,0]]))
const metrics=[stats(),stats(),stats()]
function trace(a){
  const cost=a.generations.reduce((s,g)=>s+g.instruction_cycles+g.syscall_cycles,0)
  assert.equal(cost+a.scheduler_and_loading,a.group_cycles)
}
function compare({before:b,after:c},series,exit){
  trace(b)
  trace(c)
  assert.equal(b.exit,exit)
  assert.equal(c.exit,exit)
  assert.equal(b.tx_bytes,c.tx_bytes)
  assert.equal(b.generations.length,c.generations.length)
  const [left,right]=[b.generations[0],c.generations[0]]
  assert.equal(right.elf_bytes,left.elf_bytes-16)
  assert.equal(right.code_cell_shannons,left.code_cell_shannons-1600000000)
  for(const k of ['stack_bytes','touched_bytes'])assert.equal(right[k],left[k])
  for(const k of ['instructions','instruction_cycles','syscall_cycles'])assert.ok(right[k]<=left[k],k)
  assert.ok(c.scheduler_and_loading<=b.scheduler_and_loading)
  if(series===0){
    for(const k of ['tx_sha256','signing_digest','script_hash'])assert.notEqual(c[k],b[k])
    if(c.group_cycles>b.group_cycles){
      assert.equal(c.generations.length,2)
      assert.ok(c.generations[1].instruction_cycles>b.generations[1].instruction_cycles)
    }
  }else{
    for(const k of ['tx_sha256','witness_digest','script_hash','signing_digest'])assert.equal(c[k],b[k])
    assert.deepEqual(c.generations.slice(1),b.generations.slice(1))
    assert.ok(c.group_cycles<=b.group_cycles)
  }
}
for(const suffix of ['','44','87','F44','F65','F87','512','1024']){
  const name='policy'+suffix
  const data=JSON.parse(readFileSync('target/'+name+'.json','utf8'))
  out[name]=data
  compare(data.missing_delegate,0,5)
  for(const item of data.pairs){
    const {before,after,upstream,fixed}=item
    trace(upstream)
    totals.cases++
    if(upstream.exit===0)totals.signed++
    if(after.generations.length===2)totals.delegated++
    if(after.group_cycles>before.group_cycles)totals.higher++
    totals.changed+=after.group_cycles-before.group_cycles
    assert.deepEqual(fixed.map(f=>f.tag),[0x45,0x61])
    assert.equal(new Set([item,...fixed].map(x=>x.before.script_hash)).size,3)
    for(const [n,pair] of [item,...fixed].entries()){
      compare(pair,n,upstream.exit)
      if(n)totals.fixed++
      for(const [idx,a] of [pair.before,pair.after].entries()){
        if(a.generations.length===2)assert.equal(a.generations[1].sha256,upstream.generations[0].sha256)
        for(const k of fields)metrics[n][k][idx]+=a[k]??a.generations[0][k]
      }
    }
  }
}
assert.equal(totals.cases,78)
assert.equal(totals.signed,8)
assert.equal(totals.delegated,30)
assert.equal(totals.fixed,156)
writeFileSync('target/measurements.json',JSON.stringify(out,null,2)+'\n')
console.log(JSON.stringify({totals,metrics}))
