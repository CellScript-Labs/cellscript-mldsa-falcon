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
for variant in 44 87; do
  cargo +1.92.0 build --locked --release --target riscv64imac-unknown-none-elf \
    --no-default-features --features "variant-$variant" --bin "mldsa$variant-lock-v2-rust"
  cp "target/riscv64imac-unknown-none-elf/release/mldsa$variant-lock-v2-rust" "$root/target/upstream$variant.elf"
  sha256sum "$root/target/upstream$variant.elf"
done

# Both original path dependencies resolve inside the pinned checkout layout.
cd "$root"
./scripts/zig.sh
for pair in falcon:falcon fips204:mldsa; do
  lock="$root/locks/${pair%:*}.lock"
  dest="$root/.deps/mldsa/contracts/${pair#*:}-lock-v2/Cargo.lock"
  if [[ -f "$dest" ]]; then
    cmp "$dest" "$lock"
  else
    cp "$lock" "$dest"
  fi
done
cd "$root/.deps/mldsa/contracts/falcon-lock-v2"
export CC_riscv64imac_unknown_none_elf="$root/scripts/riscv-clang"
export AR_riscv64imac_unknown_none_elf="$(rustc +1.92.0 --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin/llvm-ar"
export RUSTFLAGS="-C target-feature=-a -C link-arg=-s -C link-arg=--gc-sections -C link-arg=-T -C link-arg=ckb-contract.ld --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo --remap-path-prefix=$PWD=/falcon --remap-path-prefix=$root/.deps/code/key-vault-wasm=/utils"
cargo +1.92.0 build --locked --release --target riscv64imac-unknown-none-elf
for variant in 512 1024; do
  cp "target/riscv64imac-unknown-none-elf/release/falcon$variant-lock-v2" "$root/target/upstream$variant.elf"
  sha256sum "$root/target/upstream$variant.elf"
done
cd "$root/.deps/mldsa/contracts/mldsa-lock-v2"
export RUSTFLAGS="-C target-feature=-a -C link-arg=-s -C link-arg=--gc-sections -C link-arg=-T -C link-arg=ckb-contract.ld --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo --remap-path-prefix=$PWD=/mldsa --remap-path-prefix=$root/.deps/code/key-vault-wasm=/utils"
cargo +1.92.0 build --locked --release --target riscv64imac-unknown-none-elf
for variant in 44 65 87; do
  cp "target/riscv64imac-unknown-none-elf/release/mldsa$variant-lock-v2" "$root/target/upstreamF$variant.elf"
  sha256sum "$root/target/upstreamF$variant.elf"
done
