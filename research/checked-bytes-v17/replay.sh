#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
lab=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$lab/../.." && pwd)
compiler=$(realpath "${1:?supply the CellScript checkout containing compiler.rev}")
sdk=$(realpath "${2:?supply a ckb-sdk-rust checkout containing v5.1.0}")
mkdir -p "$repo/target"
trial=$(mktemp -d "$repo/target/checked-bytes.XXXXXXXX")
printf 'Pair evidence in %s\n' "$trial"
stage="$trial/work"
mkdir -p "$stage"/{host,compiler,before,after}
trap 'rm -r -- "$stage"' EXIT
mkdir "$stage/ckb-sdk-rust"
git -C "$sdk" archive 1fbf3d4c9b35ef90bdb9e6621a8d26edde6325ce | tar -xf - -C "$stage/ckb-sdk-rust"
git -C "$compiler" archive "$(cat "$lab/compiler.rev")" | tar -xf - -C "$stage/compiler"
for arm in before after; do
    git -C "$repo" archive "$(cat "$lab/source.rev")" | tar -xf - -C "$stage/$arm"
done
fixture="$stage/before/research/checked-extent"
git -C "$repo" archive "$(cat "$fixture/source.rev")" | tar -xf - -C "$stage/host"
cmp "$lab/src/checked.cell" "$stage/compiler/examples/checked-bytes/checked.cell"
node "$lab/prepare.mjs" "$stage/after"
export CARGO_TARGET_DIR="$repo/target/checked-bytes-compiler"
(cd "$stage/compiler" && cargo build --locked -p cellscript --bin cellc)
(cd "$stage/after/layout" && "$CARGO_TARGET_DIR/debug/cellc" lock)
node "$lab/compile.mjs" "$CARGO_TARGET_DIR/debug/cellc" "$stage/before" "$stage/after" "$trial"
mkdir -p "$trial/sources"
cp -r "$stage/after"/{layout,policy*} "$trial/sources/"

cd "$stage/host"
git apply --unidiff-zero --whitespace=error-all "$fixture/measure.patch"
git apply --unidiff-zero --whitespace=error-all "$lab/observe.patch"
"$stage/before/scripts/study-deps.sh" "$repo"
mkdir -p target
for suffix in '' 44 87 F44 F65 F87 512 1024; do
    cp "${REFERENCE_DIR:-$repo/target}/upstream$suffix.elf" target/
done
for side in before after; do ln -s "$trial/$side" "target/$side"; done
export CARGO_TARGET_DIR="$repo/target/checked-bytes-host"
cargo test --locked --test replay -- signed_lock_replay --test-threads=1 | tee "$trial/test.log"
grep -Fq 'test result: ok. 8 passed' "$trial/test.log"
cp target/policy*.json "$trial/"
node "$lab/compare.mjs" "$trial"
