#!/usr/bin/env bash
set -e
cd "$(dirname "$0")"

echo "Building Skådis Enabler SolidCraft Plugin..."
nix-shell -p cargo rustc llvmPackages.lld wasm-tools --run "
cargo build --target wasm32-unknown-unknown --release
wasm-tools component new target/wasm32-unknown-unknown/release/skadis_plugin.wasm -o plugin.wasm
INSTALL_DIR=\"\${HOME}/.local/share/solidcraft/plugins/skadis-enabler\"
mkdir -p \"\${INSTALL_DIR}/icons\"
cp plugin.wasm \"\${INSTALL_DIR}/plugin.wasm\"
cp plugin.json \"\${INSTALL_DIR}/plugin.json\"
cp -r icons/* \"\${INSTALL_DIR}/icons/\"
echo 'Build and install complete!'
"
