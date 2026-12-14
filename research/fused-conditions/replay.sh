#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
lab=$(cd "$(dirname "$0")" && pwd)
repo=${SOURCE_REPO:-$(cd "$lab/../.." && pwd)}
: "${CELLC:?use the absolute path to cellc at compiler.rev}"
mkdir -p "$repo/target"
stage=$(mktemp -d "$repo/target/fused-extent.XXXXXXXX")
trap 'rm -r -- "$stage"' EXIT
git -C "$repo" archive "$(cat "$lab/source.rev")" | tar -x -C "$stage"
cd "$stage"
git apply --unidiff-zero --whitespace=error-all "$lab/measure.patch"
"$repo/scripts/study-deps.sh" "$repo"
mkdir -p target
for suffix in '' 44 87 F44 F65 F87 512 1024; do
    cp "$repo/target/upstream$suffix.elf" target/
done
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$repo/target/fused-extent-build"}
node "$lab/../lock-extent/compile.mjs"
cargo test --locked --test replay -- signed_lock_replay --test-threads=1 | tee test.log
grep -Fq 'test result: ok. 8 passed' test.log
node "$lab/check.mjs"
cmp target/measurements.json "$lab/measurements.json"
