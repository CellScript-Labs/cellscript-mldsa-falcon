#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
core=$(cd "$(dirname "$0")" && pwd)
lab=$1
shift
repo=$(cd "$lab/../.." && pwd)
: "${CELLC:?absolute path to cellc built at compiler.rev}"
: "${CELLSCRIPT_REPO:?clean CellScript checkout at compiler.rev}"
[[ $CELLC = /* && -x $CELLC && $CELLSCRIPT_REPO = /* && $# -le 1 ]]
test "$(git -C "$CELLSCRIPT_REPO" rev-parse HEAD)" = "$(cat "$core/compiler.rev")"
git -C "$CELLSCRIPT_REPO" diff --quiet HEAD -- Cargo.toml Cargo.lock src crates
case "${1:-}" in
    '') (cd "$lab" && sha256sum --check receipts.sha256) ;;
    --archive) ;;
    --fresh) : "${CKB_BIN:?absolute path to the pinned local node}"
        [[ $CKB_BIN = /* && -x $CKB_BIN ]] ;;
    *) echo 'usage: replay.sh [--archive|--fresh]' >&2; exit 2 ;;
esac
mkdir -p "$repo/target"
stage=$(mktemp -d "$repo/target/guest-build.XXXXXXXX")
trap 'rm -r -- "$stage"' EXIT
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$repo/target/guest-cargo"}
export RUN_DIR
RUN_DIR=$(mktemp -d "$repo/target/guest-results.XXXXXXXX")
printf 'Read evidence in %s\n' "$RUN_DIR"
git -C "$repo" archive "$(cat "$lab/driver.rev")" | tar -x -C "$stage"
cd "$stage"
mkdir -p .deps target/artifacts application

git -C "$repo" archive "$(cat research/checked-v17/translation.rev)" | tar -x -C application
node research/checked-v17/check.mjs "$CELLC" "$stage/application" "$stage/target/compiled"
for dir in target/compiled/policy*-unlock; do
    name=$(basename "$dir" -unlock)
    cmp "$dir"/{compiled,independent}.elf
    cp "$dir/independent.elf" "target/artifacts/$name.elf"
done
while read -r _ file; do
    if [[ $file = target/upstream*.elf ]]; then
        cp "${REFERENCE_DIR:-$repo/target}/${file#target/}" "$file"
    fi
done < research/checked-v17/programs.sha256
sha256sum --check research/checked-v17/programs.sha256

# The node, verifier and signer stay unchanged. Extend only the test harness.
cp research/resolved-group/node.lock node/Cargo.lock
cp research/resolved-group/coverage.rs "$core/guest.rs" node/src/
sed -i 's/, owner, profile)?/, owner, profile.clone())?/g' node/src/coverage.rs
sed -i '/^\[dev-dependencies\]/a ckb-vm = "=0.24.14"\ncellscript-artifact-checker = { path = "../.deps/cellscript/crates/cellscript-artifact-checker" }' node/Cargo.toml
sed -i '/^name = ".*-signed-replay"$/,/^\]$/ { / "ckb-types",/a\ "ckb-vm",
}' node/Cargo.lock
# Keep the Cargo package paths stable across disposable builds.
node --input-type=module <<'JS'
import { readFileSync, writeFileSync } from 'node:fs'
const path = 'node/Cargo.toml'
const manifest = readFileSync(path, 'utf8')
writeFileSync(path, manifest.replace(/"\.\.\/\.deps\/cellscript(\/crates\/[^"]+)"/g,
    (_, suffix) => JSON.stringify(process.env.CELLSCRIPT_REPO + suffix)))
JS
patch --batch --fuzz=0 -p1 < "$lab/receipts.patch"
case "${1:-}" in
    --fresh)
        ln -s "${CKB_REPO:-$repo/.deps/ckb}" .deps/ckb
        test "$(git -C .deps/ckb rev-parse HEAD)" = "$(cat node/ckb.rev)"
        cargo run --locked --manifest-path node/Cargo.toml ;;
    --archive)
        (cd research/checked-v17 && sha256sum --check receipts.sha256)
        cp research/checked-v17/receipts/signed*.json "$RUN_DIR/" ;;
    '') cp "$lab"/receipts/signed*.json "$RUN_DIR/" ;;
esac
cargo test --locked --manifest-path node/Cargo.toml receipts::replay_fresh_chain -- --ignored --exact | tee "$RUN_DIR/replay.log"
grep -Fq 'test result: ok. 1 passed; 0 failed;' "$RUN_DIR/replay.log"
bash "$core/sdk.sh"
CHECK_FRESH_NODE="${1:-}" node "$core/audit.mjs" "$RUN_DIR" | tee "$RUN_DIR/summary.json"
if [[ -z ${1:-} ]]; then
    for file in guest.jsonl chunks.jsonl coverage.jsonl verified.json summary.json; do
        cmp "$RUN_DIR/$file" "$lab/receipts/$file"
    done
fi
