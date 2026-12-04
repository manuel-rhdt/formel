#!/usr/bin/env bash
# Assembles @manuel-rhdt/formel-fonts in DIR from the fonts and licence texts the demo already
# carries in web/fonts, so the repository holds each font once.
#
# Usage: formel-wasm/fonts/assemble.sh DIR
set -euo pipefail
cd "$(dirname "$0")/../.."
dir=${1:?usage: $0 DIR}
mkdir -p "$dir"
cp web/fonts/stixtwo-math.otf "$dir/stix-two-math.otf"
cp web/fonts/newcomputermodern-math.otf "$dir/new-computer-modern-math.otf"
cp web/fonts/OFL-1.1.txt web/fonts/GUST-FONT-LICENSE.txt "$dir/"
cp formel-wasm/fonts/package.json formel-wasm/fonts/README.md "$dir/"
