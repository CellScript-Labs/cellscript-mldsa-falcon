// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'

const dir = process.argv[2]
const read = name => JSON.parse(readFileSync(join(dir, name + '.json')))
const builds = read('admission')
assert.equal(builds.length, 32)
const metrics = ['instructions', 'instruction_cycles', 'ecalls', 'syscall_cycles', 'stack_bytes', 'touched_bytes']
const increases = []
const series = {}
let cases = 0, signed = 0, delegated = 0, fixed = 0

function trace(record) {
  const bytes = Buffer.from(record.packed, 'hex')
  assert.equal(bytes.length, record.tx_bytes)
  assert.equal(createHash('sha256').update(bytes).digest('hex'), record.tx_sha256)
  assert.equal(record.group_cycles, record.generations.reduce(
    (sum, g) => sum + g.instruction_cycles + g.syscall_cycles, record.scheduler_and_loading))
}
function compare(policy, label, pair, exit, tag, verifier) {
  const { before, after } = pair
  const kind = tag === null ? 'data2' : 'fixed-' + tag.toString(16)
  const totals = series[kind] ??= { count: 0, before: 0, after: 0, parentEcallDelta: 0, higher: 0 }
  totals.count++
  assert.equal(before.generations.length, after.generations.length)
  for (const side of ['before', 'after']) {
    const result = pair[side]
    trace(result)
    assert.equal(result.exit, exit)
    const matches = builds.filter(b => b.policy === policy && b.side === side)
    assert.deepEqual(matches.map(b => b.mode), ['compiled', 'independent'])
    for (const item of matches) {
      assert.equal(result.generations[0].sha256, item.elf)
      assert.equal(result.generations[0].elf_bytes, item.bytes)
    }
    if (result.generations.length === 2) assert.equal(result.generations[1].sha256, verifier)
    totals[side] += result.group_cycles
  }
  assert.equal(before.tx_bytes, after.tx_bytes)
  if (after.group_cycles > before.group_cycles) totals.higher++
  const [a, b] = [before.generations[0], after.generations[0]]
  totals.parentEcallDelta += b.ecalls - a.ecalls
  if (tag !== null) {
    for (const key of ['packed', 'input', 'script_hash', 'signing_digest', 'witness_digest']) {
      assert.ok(before[key])
      assert.equal(before[key], after[key])
    }
    assert.deepEqual(before.generations.slice(1), after.generations.slice(1))
    if (after.group_cycles > before.group_cycles) increases.push({ policy, label, kind, key: 'group_cycles' })
    fixed++
  }
  for (const key of metrics) {
    assert.ok(Number.isSafeInteger(a[key]) && Number.isSafeInteger(b[key]))
    if (b[key] > a[key]) increases.push({ policy, label, kind, key, before: a[key], after: b[key] })
  }
  if (exit === 0 && b.ecalls >= a.ecalls) increases.push({ policy, label, kind, key: 'duplicate decode' })
}

for (const suffix of ['', '44', '87', 'F44', 'F65', 'F87', '512', '1024']) {
  const name = 'policy' + suffix
  const group = read(name)
  const image = side => builds.find(b => b.policy === name && b.side === side && b.mode === 'compiled').bytes
  const before = image('before'), after = image('after')
  assert.ok([before, after].every(n => Number.isSafeInteger(n) && n > 0))
  if (after > before) increases.push({ policy: name, kind: 'image', key: 'elf_bytes', before, after })
  compare(name, 'missing', group.missing_delegate, 5, null, null)
  const count = ['512', '1024'].includes(suffix) ? 9 : 10
  assert.equal(group.pairs.length, count)
  assert.equal(new Set(group.pairs.map(row => row.case)).size, count)
  for (const row of group.pairs) {
    trace(row.upstream)
    const actual = row.upstream.exit
    const hash = row.upstream.generations[0].sha256
    cases++
    if (actual === 0) signed++
    if (row.after.generations.length === 2) delegated++
    compare(name, row.case, row, actual, null, hash)
    assert.deepEqual(row.fixed.map(f => f.tag), [0x45, 0x61])
    assert.equal(new Set([row, ...row.fixed].map(p => p.before.script_hash)).size, 3)
    for (const pair of row.fixed) compare(name, row.case, pair, actual, pair.tag, hash)
  }
}
assert.deepEqual({ cases, signed, delegated, fixed }, { cases: 78, signed: 8, delegated: 30, fixed: 156 })
writeFileSync(join(dir, 'cost.json'), JSON.stringify({ series, increases }, null, 2) + '\n')
console.log(series)
// The child and signing digest are controlled only in the fixed series.
// An instruction and its cycle charge describe the same work.
const blocking = increases.filter(row => row.key === 'duplicate decode' || row.kind === 'image' ||
  (row.kind.startsWith('fixed-') && ['group_cycles', 'stack_bytes', 'touched_bytes'].includes(row.key)))
assert.equal(blocking.length, 0, 'Review fixed VM costs, image size and repeated decodes before adoption')
