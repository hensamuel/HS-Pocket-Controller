#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
out="${1:-$root/dist}"
mkdir -p "$out"; out="$(realpath "$out")"
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT
app="$tmp/AppDir"
bash "$root/packaging/linux/stage.sh" "$app"
cp "$root/packaging/linux/hs-pocket-controller.desktop" "$app/"
cp "$root/packaging/linux/hs-pocket-controller.svg" "$app/"
ln -s hs-pocket-controller.svg "$app/.DirIcon"
cat > "$app/AppRun" <<'EOF'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
exec "$HERE/usr/bin/hpc-receiver" "$@"
EOF
chmod 755 "$app/AppRun"
# AppImage deliberadamente usa as bibliotecas gráficas da distribuição.
# APPIMAGETOOL deve apontar para uma versão instalada/confiável da ferramenta.
tool="${APPIMAGETOOL:-appimagetool}"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/desktop/Cargo.toml" | head -1)"
ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 "$tool" "$app" "$out/HS-Pocket-Controller-v$version-x86_64.AppImage"
