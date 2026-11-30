#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

echo "==> Checking source line limits (<= 1000 lines)"
python3 scripts/check_loc.py

echo "==> Verifying Digital DNA hashes"
python3 -c "import pathlib, sys; sys.path.insert(0, 'intelligence'); from agent_dsi.cognition.understand import load_dna_instructions; b = load_dna_instructions(pathlib.Path('specifications')); print('Verified DNA v' + b.dna_version, len(b.documents), 'files')"

echo "==> Building Svelte UI bundle (esbuild, no Vite)"
npm --prefix interface run check
npm --prefix interface run build

echo "==> Building Rust release binaries (dsi-runtime, dsi-cli)"
cargo build --offline --release --bin dsi-runtime --bin dsi-cli

echo "==> Packaging macOS release bundle into dist-release/"
mkdir -p dist-release/bin dist-release/ui dist-release/specifications
cp target/release/dsi-runtime dist-release/bin/
cp target/release/dsi-cli dist-release/bin/
cp -R interface/dist/* dist-release/ui/
cp -R specifications/* dist-release/specifications/
cp installer/macos/org.agentdsi.daemon.plist dist-release/
ls -lh dist-release/bin/dsi-runtime dist-release/bin/dsi-cli
