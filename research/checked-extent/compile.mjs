// SPDX-License-Identifier: MIT
import {strict as assert} from 'node:assert';
import {execFileSync} from 'node:child_process';
import {readFileSync, writeFileSync, mkdirSync, copyFileSync} from 'node:fs';
import {dirname, join, resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
const lab = dirname(fileURLToPath(import.meta.url));
const policies = ['policy','policy44','policy87','policyF44','policyF65','policyF87','policy512','policy1024'];
const run=(...args)=>execFileSync(process.env.CELLC,args,{stdio:'inherit'});
for(const name of policies){
  const dir='research/authoring-v16/source/'+name;
  const before=readFileSync('research/failure-abi/source/'+name+'/src/main.cell','utf8')
    .replace('public lock unlock()', 'pub lock unlock()');
  const width=Number(before.match(/witness::bounded_lock\(input, (\d+)\)/)[1]);
  const end=Number(before.match(/witness::u32_le\(input, 8\) == (\d+)/)[1]);
  assert.equal(width+20,end);
  const after=before.replace('pub lock unlock()', 'use cellscript::checked_bytes::{lock_end_matches};\n\npub lock unlock()')
    .replace('source::group_input(0)', 'source::group_input_view(0)')
    .replace(/    \/\/ In a canonical[^]*?(?=    let bytes = witness::bounded_lock)/,
      '    require lock_end_matches(input, '+width+') else PolicyError::InvalidLockLength;\n');
  assert(!after.includes('witness::u32_le'));
  const build=(arm,code)=>{
    const root=resolve('target',arm,name);
    mkdirSync(root+'/src',{recursive:true});
    copyFileSync(dir+'/Cell.toml',root+'/Cell.toml');
    copyFileSync(dir+'/Cell.lock',root+'/Cell.lock');
    if(arm==='after')copyFileSync(join(lab,'checked.cell'),root+'/src/checked.cell');
    const entry=root+'/src/main.cell';
    writeFileSync(entry,code);
    const file=root+'.elf';
    run(entry,'--entry-lock','unlock','--target','riscv64-elf','--target-profile','ckb','--artifact-assurance','independent','-o',file);
    run('verify-artifact',file);
    const meta=JSON.parse(readFileSync(file+'.meta.json','utf8'));
    assert.equal(meta.runtime.proof_plan_soundness.issue_count,0);
    assert.equal(meta.typed_semantics.failure_abi.assignments.length,3);
    assert.equal(meta.runtime.proof_plan.length,arm==="before"?33:32);
    assert.deepEqual(meta.runtime.fail_closed_runtime_features??[],[]);
    const verifiers=meta.runtime.trusted_external_verifiers;
    assert.equal(verifiers.length,1);
    assert.equal(verifiers[0].compiler_proves_internal_semantics,false);
    console.log(name,arm,meta.runtime.proof_plan.length,readFileSync(file).length);
    return {verifiers,effects:meta.locks.find(lock=>lock.name==='unlock').effects,abi:meta.typed_semantics.failure_abi};
  };
  assert.deepEqual(build('before',before),build('after',after));
}
