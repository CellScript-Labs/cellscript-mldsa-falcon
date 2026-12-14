// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'

const [compiler, before, after, output] = process.argv.slice(2)
const read = path => JSON.parse(readFileSync(path))
const sha = bytes => createHash('sha256').update(bytes).digest('hex')
const entries = ['policy', 'policy44', 'policy87', 'policyF44', 'policyF65', 'policyF87', 'policy512', 'policy1024']
const records = []
for (const policy of entries) {
  const name = 'unlock'
  const kind = 'lock'
  const sides = []
  for (const [side, source] of [['before', before], ['after', after]]) {
    const folder = join(output, side, policy)
    mkdirSync(folder, { recursive: true })
    const run = (...args) => execFileSync(compiler, args, { cwd: source, stdio: ['ignore', 'pipe', 'inherit'] })
    if (side === 'after') execFileSync(compiler, ['lock'], { cwd: join(source, policy), stdio: 'inherit' })
    const modes = []
    for (const mode of ['compiled', 'independent']) {
      const elf = join(folder, mode + '.elf')
      const sdk = join(folder, mode)
      run('./' + policy, '--entry-lock', name, '--target', 'riscv64-elf', '--target-profile', 'ckb',
        '--artifact-assurance', mode, '-o', elf)
      run('verify-artifact', elf, '--expect-target-profile', 'ckb', '--deny-fail-closed',
        '--verify-sources', '--artifact-assurance', mode)
      const meta = read(elf + '.meta.json')
      const plans = meta.runtime.proof_plan
      assert.ok(plans.length > 0)
      assert.equal(meta.runtime.proof_plan_soundness.issue_count, 0)
      assert.equal(meta.runtime.proof_plan_soundness.checked_records, plans.length)
      assert.deepEqual(meta.runtime.fail_closed_runtime_features ?? [], [])
      const endpoints = meta[kind + 's'].filter(row => row.name === name)
      assert.equal(endpoints.length, 1)
      const [entry] = endpoints
      run('gen-builder', '--target', 'typescript', '--metadata', elf + '.meta.json', '-o', sdk)
      const manifest = read(join(sdk, 'cellscript-builder-manifest.json'))
      assert.equal(manifest.artifact_hash, meta.artifact_hash)
      assert.equal(manifest.verified_bundle_id, meta.verified_artifact.verified_bundle_id ?? null)
      const generated = manifest[kind + 's'].filter(row => row.name === name)
      assert.equal(generated.length, 1)
      assert.deepEqual(generated[0].effects, entry.effects)
      const verifiers = meta.runtime.trusted_external_verifiers
      assert.equal(verifiers.length, 1)
      assert.equal(verifiers[0].compiler_proves_internal_semantics, false)
      const log = execFileSync('npm', ['test'], { cwd: sdk, encoding: 'utf8' })
      const count = key => Number(log.match(new RegExp('^# ' + key + ' ([0-9]+)$', 'm'))?.[1])
      assert.ok(count('pass') > 0 && count('fail') === 0 && count('skipped') >= 0)
      const code = readFileSync(elf)
      const record = {
        elf: sha(code), bytes: code.length, proofs: plans.length, effects: entry.effects,
        verifiers, accesses: entry.ckb_runtime_accesses, failure: meta.typed_semantics.failure_abi,
        passed: count('pass'), skipped: count('skipped')
      }
      assert.equal(record.failure.assignments.length, 3)
      assert.deepEqual(Object.fromEntries(record.failure.assignments.map(a => [a.variant, a.exit])),
        { InvalidParamId: 40, InvalidLockLength: 43, InvalidLockArgsLength: 44 })
      modes.push({ record, plans })
      records.push({ policy, name, side, mode, ...record })
    }
    assert.deepEqual(modes[0], modes[1])
    assert.deepEqual(readFileSync(join(folder, 'compiled.elf')), readFileSync(join(folder, 'independent.elf')))
    for (const suffix of ['.elf', '.elf.meta.json']) {
      copyFileSync(join(folder, 'compiled' + suffix), join(output, side, policy + suffix))
    }
    sides.push(modes[0].record)
  }
  assert.deepEqual(sides[0].failure, sides[1].failure)
  assert.deepEqual(sides[0].effects, sides[1].effects)
  assert.deepEqual(sides[0].verifiers, sides[1].verifiers)
}
writeFileSync(join(output, 'admission.json'), JSON.stringify(records, null, 2) + '\n')
