// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync, readdirSync } from 'node:fs'
import { join } from 'node:path'

const root = process.argv[2]
const text = file => readFileSync(file, 'utf8').trim()
const read = name => JSON.parse(text(join(root, name)))
const lines = name => text(join(root, name)).split('\n').map(line => JSON.parse(line))
const sha = file => '0x' + createHash('sha256').update(readFileSync(file)).digest('hex')
const campaigns = readdirSync(root).filter(name => /^signed.*\.json$/.test(name)).sort()
const slh = text('node/Cargo.toml').includes('slh-dsa-signed-replay')
assert.deepEqual(campaigns, slh ? ['signed.json'] : ['signed-falcon.json', 'signed-fips204.json', 'signed.json'])
const sdk = read('verified.json')
const checker = lines('coverage.jsonl')
const groups = lines('guest.jsonl')
const chunks = lines('chunks.jsonl')
const ok = groups.filter(g => g.kind === 'accepted')
assert.equal(ok.length, campaigns.length * 6)
assert.equal(groups.length, ok.length * 3 + campaigns.length * 2)
assert.equal(chunks.length, groups.length)
assert.equal(checker.length, ok.length)
assert.equal(sdk.length, ok.length)
const cases = new Map()
const deployments = new Set()
const targets = new Map()
const key = (tx, group) => JSON.stringify([tx, group])
for (const name of campaigns) {
    const trial = read(name)
    const deployment = trial.deployment.tx_hash
    assert.ok(!deployments.has(deployment))
    deployments.add(deployment)
    assert.equal(trial.revision, text('node/ckb.rev'))
    assert.equal(trial.deployment.status.status, 'committed')
    if (process.env.CHECK_FRESH_NODE === '--fresh') assert.equal(trial.binary_sha256, sha(process.env.CKB_BIN))
    const domain = slh ? 'ckb-sphincs+-msg' : name === 'signed-falcon.json' ? 'ckb-falcon-msg' : 'ckb-mldsa-msg'
    for (const translated of [false, true]) {
        const steps = translated ? trial.cellscript : trial.original
        assert.equal(steps.length, 2)
        for (const [i, step] of steps.entries()) {
            assert.equal(step.status.status, 'committed')
            const tx = step.tx_hash
            const matched = ok.filter(g => g.tx === tx)
            assert.deepEqual(matched.map(g => g.group), i ? [[0]] : [[0, 2], [1]])
            assert.deepEqual(matched.map(g => g.signed), step.messages)
            assert.equal(matched.reduce((sum, g) => sum + BigInt(g.cycles), 0n), BigInt(step.cycles))
            for (const group of matched) {
                const id = key(tx, group.group)
                assert.ok(!cases.has(id))
                cases.set(id, { group, trial, translated, deployment, domain })
            }
            assert.equal(step.rejected.length, i ? 4 : 3)
            for (const reject of step.rejected) {
                assert.equal(reject.matched_expected, true)
                const target = matched.find(g => 'Inputs[' + g.group[0] + '].Lock' === reject.expected.source)
                assert.ok(target)
                const index = key(target.signed, reject.label)
                assert.ok(!targets.has(index))
                targets.set(index, { target, exit: reject.expected.error_code })
            }
        }
    }
}
const pairs = new Map()
for (const [i, g] of ok.entries()) {
    const review = sdk[i]
    const row = checker[i]
    const { trial, translated, deployment, domain } = cases.get(key(g.tx, g.group))
    assert.equal(g.exit, 0)
    assert.equal(g.domain, domain)
    assert.equal(g.translated, translated)
    assert.equal(g.tx, review.transaction)
    assert.equal(g.tx, row.transaction)
    assert.equal(g.owner, row.lock)
    assert.equal(g.digest, g.signed)
    for (const k of ['group', 'translated', 'digest', 'descriptor']) assert.deepEqual(g[k], review[k])
    for (const k of ['group', 'translated', 'digest', 'descriptor', 'packed', 'domain', 'updates']) assert.deepEqual(g[k], row[k])
    assert.equal(review.deployment, deployment)
    assert.equal(g.verifier, review.verifier)
    for (const hash of translated ? [review.policy, g.verifier] : [g.verifier]) {
        const j = trial.code_hashes.indexOf(hash)
        assert.ok(j >= 0 && j === trial.code_hashes.lastIndexOf(hash))
        const file = trial.files[j]
        assert.match(file, /^target\/(?:artifacts\/policy|upstream)\w*\.elf$/)
        assert.equal(sha(file), trial.sha256[j])
        if (hash === g.verifier) {
            const index = Buffer.alloc(4)
            index.writeUInt32LE(j)
            assert.equal(g.dep, deployment + index.toString('hex'))
        }
    }
    if (pairs.has(review.policy)) assert.equal(pairs.get(review.policy), g.verifier)
    pairs.set(review.policy, g.verifier)
}
assert.equal(pairs.size, slh ? 1 : 8)
assert.equal(new Set(pairs.values()).size, pairs.size)
for (const [i, g] of groups.entries()) {
    const missing = g.kind === 'absent lock field'
    assert.equal(g.ran_verifier, !(missing && g.translated))
    if (missing) {
        assert.equal(g.policy_domain, null)
        assert.equal(g.policy_hash, null)
    } else {
        assert.equal(g.policy_domain, g.domain.replace(/-msg$/, '-sct'))
        assert.match(g.policy_hash, /^0x[0-9a-f]{64}$/)
    }
    assert.match(g.trace, /^0x[0-9a-f]{64}$/)
    assert.equal(g.mutations, g.translated && g.ran_verifier ? 8 : 6)
    assert.equal(chunks[i].owner, g.owner)
    assert.equal(chunks[i].packed, g.packed)
    assert.equal(chunks[i].updates.length, g.updates)
    if (g.kind === 'accepted') continue
    const id = key(g.signed, g.kind)
    const { target, exit } = targets.get(id)
    targets.delete(id)
    assert.notEqual(exit, 0)
    assert.equal(g.exit, exit)
    for (const k of ['owner', 'group', 'domain', 'translated', 'dep', 'verifier']) {
        assert.deepEqual(g[k], target[k])
    }
    assert.notEqual(g.packed, target.packed)
    if (missing) {
        const complete = slh && !g.translated
        assert.equal(g.digest, complete ? target.digest : null)
        assert.equal(g.updates, complete ? target.updates : 0)
    } else {
        assert.equal(g.policy_hash, target.policy_hash)
        assert.equal(g.digest === target.digest, g.kind.endsWith('group signature'))
    }
    assert.equal(g.tx === target.tx, g.kind !== 'different output data')
}
assert.equal(targets.size, 0)
const sum = k => groups.reduce((total, g) => total + g[k], 0)
console.log(JSON.stringify({
    deployments: campaigns.length, spends: campaigns.length * 4, verifiers: pairs.size,
    acceptedGroups: ok.length, rejectedGroups: groups.length - ok.length,
    missingLockControls: groups.filter(g => g.kind === 'absent lock field').length,
    verifierExecutions: groups.filter(g => g.ran_verifier).length,
    messageReconstructions: groups.filter(g => g.digest !== null).length,
    deliveredBytes: sum('bytes'), events: sum('events'), updates: sum('updates'), rejectedMutations: sum('mutations')
}, null, 2))
