#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
work="$RUN_DIR/sdk"
mkdir -p "$work/research/"{operation-review,wallet-coverage,resolved-group}
ln -s "$RUN_DIR" "$work/research/resolved-group/repeat"
cp research/wallet-coverage/{wire,check}.mjs "$work/research/wallet-coverage/"
patch --batch --fuzz=0 -d "$work" -p1 < research/deployed-review/deployment.patch
node --input-type=module - "$PWD/target/compiled" "$work" <<'NODE'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import {createHash} from 'node:crypto'
const [root,work] = process.argv.slice(2)
const read = file=>fs.readFileSync(file)
const records = []
for(const entry of fs.readdirSync(root).filter(t=>/^policy\w*-unlock$/.test(t)).sort()){
 const dir=root+'/'+entry
 const elf=read(dir+'.elf')
 const meta=JSON.parse(read(dir+'.elf.meta.json'))
 const sha256=createHash('sha256').update(elf).digest('hex')
 const name=entry.replace(/-unlock$/,'')
 assert.deepEqual(elf,read('target/artifacts/'+name+'.elf'))
 records.push({entry,artifact:meta.artifact_hash,sha256})
 for (const mode of ['compiled','independent']){
  const base=work+'/'+mode+'/'+name
  fs.mkdirSync(base,{recursive:true})
  for(const [src,dst] of [['','sdk'],['.elf','lock.elf'],['.elf.meta.json','lock.elf.meta.json']]){
   const from=dir+'/'+mode+src
   const to=base+'/'+dst
   if(fs.existsSync(to))assert.equal(fs.readlinkSync(to),from)
   else fs.symlinkSync(from,to)
  }
 }
}
assert.ok(records.length)
fs.writeFileSync(work+'/research/operation-review/records.json',JSON.stringify(records,null,2)+'\n')
NODE
for mode in compiled independent; do
    (cd "$work/research/wallet-coverage" && node check.mjs "$work/$mode")
done
cmp "$work"/{compiled,independent}/review.json
cp "$work/compiled/review.json" "$RUN_DIR/verified.json"
