#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
DIST="$ROOT/dist"
VERSION="0.1.0"
ARCH="$(uname -m)"

mkdir -p "$DIST"
cd "$ROOT"
cargo build --release

PORTABLE="$DIST/noiris-$VERSION-linux-$ARCH"
rm -rf "$PORTABLE"
mkdir -p "$PORTABLE"
cp target/release/noiris "$PORTABLE/"
cp README.md LICENSE assets/noiris.svg "$PORTABLE/"
tar -C "$DIST" -czf "$DIST/noiris-$VERSION-linux-$ARCH.tar.gz" "$(basename "$PORTABLE")"

if command -v dpkg-deb >/dev/null 2>&1; then
    PKG="$DIST/deb/noiris"
    rm -rf "$DIST/deb"
    mkdir -p "$PKG/DEBIAN" "$PKG/usr/bin" "$PKG/usr/share/applications" "$PKG/usr/share/icons/hicolor/scalable/apps"
    cp target/release/noiris "$PKG/usr/bin/noiris"
    chmod 0755 "$PKG/usr/bin/noiris"
    cp assets/noiris.svg "$PKG/usr/share/icons/hicolor/scalable/apps/noiris.svg"

    DEB_ARCH="$(dpkg --print-architecture 2>/dev/null || echo "$ARCH")"
    cat > "$PKG/DEBIAN/control" <<EOF
Package: noiris
Version: $VERSION
Section: graphics
Priority: optional
Architecture: $DEB_ARCH
Maintainer: Mr-BlackHat-lab
Description: Convert images to ASCII art
Homepage: https://github.com/Mr-BlackHat-lab/noiris
EOF

    cat > "$PKG/usr/share/applications/noiris.desktop" <<'EOF'
[Desktop Entry]
Name=Noiris
Comment=Convert images to ASCII art
Exec=noiris
Icon=noiris
Terminal=false
Type=Application
Categories=Graphics;2DGraphics;
EOF

    dpkg-deb --build "$PKG" "$DIST/noiris-$VERSION-linux-$DEB_ARCH.deb"
fi

printf 'Linux packages created in %s\n' "$DIST"
