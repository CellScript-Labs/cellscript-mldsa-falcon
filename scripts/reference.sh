#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
./scripts/prepare.sh
mkdir -p target
cd .deps/mldsa/contracts/mldsa-lock-v2-rust
unset CARGO_TARGET_DIR
# The reference ships no lockfile. Resolve once and keep it alongside this study.
if [[ -f Cargo.lock ]]; then
  cmp Cargo.lock "$root/locks/mldsa65.lock"
else
  cp "$root/locks/mldsa65.lock" Cargo.lock
fi
# Keep the upstream .cargo/config.toml flags when normalizing Cargo paths.
export RUSTFLAGS="-C target-feature=+zba,+zbb,+zbc,+zbs,-a -C link-arg=-s -C link-arg=--gc-sections -C link-arg=-T -C link-arg=ckb-contract.ld --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo"
cargo +1.92.0 build --locked --release --target riscv64imac-unknown-none-elf
cp target/riscv64imac-unknown-none-elf/release/mldsa65-lock-v2-rust "$root/target/upstream.elf"
sha256sum "$root/target/upstream.elf"
