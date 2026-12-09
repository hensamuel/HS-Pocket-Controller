#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
out="${1:-$root/dist}"
mkdir -p "$out"; out="$(realpath "$out")"
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT
version="$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/desktop/Cargo.toml" | head -1)"
version="${version/-dev/~dev}"
bash "$root/packaging/linux/stage.sh" "$tmp"
install -Dm644 "$root/packaging/linux/70-hs-pocket-controller.rules" "$tmp/usr/lib/udev/rules.d/70-hs-pocket-controller.rules"
install -Dm644 "$root/packaging/linux/hs-pocket-controller.conf" "$tmp/usr/lib/modules-load.d/hs-pocket-controller.conf"
mkdir -p "$tmp/DEBIAN"
cat > "$tmp/DEBIAN/control" <<EOF
Package: hs-pocket-controller
Version: $version
Architecture: amd64
Maintainer: HS Pocket Controller
Depends: libc6 (>= 2.35), libgcc-s1, libgl1, libegl1, libx11-6, libxkbcommon0, libwayland-client0, libudev1, udev, kmod
Section: games
Priority: optional
Description: Receptor do HS Pocket Controller
 Use o celular Android como gamepad do computador.
EOF
cat > "$tmp/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e
if [ "$1" = configure ]; then
    modprobe uinput || true
    udevadm control --reload-rules || true
    udevadm trigger --subsystem-match=misc --sysname-match=uinput || true
fi
EOF
chmod 755 "$tmp/DEBIAN/postinst"
dpkg-deb --root-owner-group --build "$tmp" "$out/hs-pocket-controller_${version}_amd64.deb"
