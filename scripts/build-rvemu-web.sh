#!/bin/sh
# Build the browser version: rvemu WASM wrapper, kernel image, and static files.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$ROOT"

IMAGE=$("$ROOT/scripts/build-rvemu-image.sh")
RVEMU_DIR=$("$ROOT/scripts/ensure-rvemu.sh" --source)

HOST=$(rustc -vV | awk '/^host:/ { print $2 }')
TOOLCHAIN=$(rustup show active-toolchain | awk '{ print $1 }')
if ! rustup target list --installed --toolchain "$TOOLCHAIN" | grep -qx wasm32-unknown-unknown; then
    echo "Installing the wasm32-unknown-unknown target for $TOOLCHAIN..." >&2
    rustup target add --toolchain "$TOOLCHAIN" wasm32-unknown-unknown >&2
fi

BUILD_DIR="$ROOT/target/rvemu-web"
mkdir -p "$BUILD_DIR/src"
cp "$ROOT/web/rvemu-web/lib.rs" "$BUILD_DIR/src/lib.rs"
cat > "$BUILD_DIR/Cargo.toml" <<EOF
[package]
name = "rvemu-web"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["cdylib"]

[workspace]

[profile.release]
opt-level = 3

[dependencies]
rvemu-core = { package = "rvemu", path = "$RVEMU_DIR" }
EOF

# Build from outside the repository to avoid riscvrogue's bare-metal Cargo
# configuration, while keeping the pinned project toolchain.
(cd / && RUSTUP_TOOLCHAIN="$TOOLCHAIN" \
    RUSTFLAGS="-C link-arg=--import-undefined -C link-arg=--export-memory" \
    cargo build --quiet --release --target wasm32-unknown-unknown \
        --manifest-path "$BUILD_DIR/Cargo.toml" >&2)

cp "$BUILD_DIR/target/wasm32-unknown-unknown/release/rvemu_web.wasm" "$ROOT/web/rvemu-web.wasm"
cp "$ROOT/$IMAGE" "$ROOT/web/riscvrogue.bin"

echo "Built web/rvemu-web.wasm and web/riscvrogue.bin"
