// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict'
import { copyFileSync, readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = process.argv[2]
const lab = fileURLToPath(new URL('./src/', import.meta.url))
const read = file => readFileSync(file, 'utf8')
const sample = read(join(lab, 'main.cell'))
const declarations = sample.slice(sample.indexOf('const KEY_BYTES:'), sample.indexOf('const PARAMETER:'))
const original = read(join(root, 'policy/src/main.cell'))
const guards = original.slice(original.indexOf('    require lock_extent('), original.indexOf('    require (signed_flag'))
const binding = sample.slice(sample.indexOf('    require let FlagRead::'), sample.indexOf('    require (signed_flag'))
assert.ok(declarations && guards && binding)
copyFileSync(join(lab, 'checked.cell'), join(root, 'layout/src/checked.cell'))
for (const [policy, key, signature] of [
  ['policy', 1952, 3309], ['policy44', 1312, 2420], ['policy87', 2592, 4627],
  ['policyF44', 1312, 2420], ['policyF65', 1952, 3309], ['policyF87', 2592, 4627],
  ['policy512', 897, 666], ['policy1024', 1793, 1280]
]) {
  const file = join(root, policy, 'src/main.cell')
  const before = read(file)
  const expected = 'const SIGNED_BYTES: u64 = ' + (1 + key + signature) + ';\n'
  assert.equal(before.split(expected).length, 2)
  assert.equal(before.split(guards).length, 2)
  const wire = declarations.replace('= 1952;', '= ' + key + ';').replace('= 3309;', '= ' + signature + ';')
  const after = before.replace(expected, wire).replace(guards, binding)
  if (policy === 'policy') assert.equal(after, sample)
  // Preserve each provider's own parameter and verifier identity.
  assert.equal(after.slice(after.indexOf('    require (signed_flag')), before.slice(before.indexOf('    require (signed_flag')))
  writeFileSync(file, after)
}
