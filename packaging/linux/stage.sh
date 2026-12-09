#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
dest="${1:?Informe a pasta de destino}"
binary="${2:-$root/desktop/target/release/hpc-receiver}"
install -Dm755 "$binary" "$dest/usr/bin/hpc-receiver"
install -Dm644 "$root/packaging/linux/hs-pocket-controller.desktop" "$dest/usr/share/applications/hs-pocket-controller.desktop"
install -Dm644 "$root/packaging/linux/hs-pocket-controller.svg" "$dest/usr/share/icons/hicolor/scalable/apps/hs-pocket-controller.svg"
install -Dm644 "$root/LICENSE" "$dest/usr/share/licenses/hs-pocket-controller/LICENSE"
