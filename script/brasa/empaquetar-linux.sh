#!/usr/bin/env bash
# Compila Brasa en release para Linux y genera el paquete .deb y el archivo portable .tar.gz.
#
# Uso:
#   bash script/brasa/empaquetar-linux.sh [--sin-compilar]
set -euo pipefail

SIN_COMPILAR=0
for arg in "$@"; do
  case "$arg" in
    --sin-compilar) SIN_COMPILAR=1 ;;
    *) echo "Argumento desconocido: $arg" >&2; exit 1 ;;
  esac
done

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
VERSION="$(head -n 1 "$ROOT/VERSION" | tr -d '[:space:]')"
UNAME_ARCH="$(uname -m)"

case "$UNAME_ARCH" in
  x86_64)
    ARCH="x64"
    DEB_ARCH="amd64"
    ;;
  aarch64|arm64)
    ARCH="arm64"
    DEB_ARCH="arm64"
    ;;
  *)
    echo "Arquitectura Linux no soportada: $UNAME_ARCH" >&2
    exit 1
    ;;
esac

DIST="$ROOT/dist"
mkdir -p "$DIST"

if [[ "$SIN_COMPILAR" -eq 0 ]]; then
  export GIT_RELEASE_TAG="v$VERSION"
  export CARGO_BIN_NAME="oss"
  export BRASA_APP_NAME="Brasa"
  export CARGO_FULL_PROFILE="release"
  (cd "$ROOT" && cargo build --release -p brasa --bin brasa --features release_bundle)
fi

BIN="$ROOT/target/release/brasa"
if [[ ! -f "$BIN" ]]; then
  echo "No se encuentra el binario compilado en $BIN" >&2
  exit 1
fi

# --- 1. Paquete .deb (Debian, Ubuntu, Mint, Pop!_OS...) ---
DEB_STAGE="$DIST/deb-stage-$DEB_ARCH"
rm -rf "$DEB_STAGE"
mkdir -p "$DEB_STAGE/DEBIAN" "$DEB_STAGE/opt/brasa/resources" "$DEB_STAGE/usr/bin" "$DEB_STAGE/usr/share/applications"

install -m 755 "$BIN" "$DEB_STAGE/opt/brasa/brasa"
strip "$DEB_STAGE/opt/brasa/brasa" || true
cp -a "$ROOT/resources/bundled" "$DEB_STAGE/opt/brasa/resources/bundled"
install -m 644 "$ROOT/LICENSE-AGPL" "$DEB_STAGE/opt/brasa/LICENSE-AGPL.txt"
install -m 644 "$ROOT/LICENSE-MIT" "$DEB_STAGE/opt/brasa/LICENSE-MIT.txt"
ln -s /opt/brasa/brasa "$DEB_STAGE/usr/bin/brasa"

for size in 16x16 24x24 32x32 48x48 64x64 128x128 256x256 512x512; do
  if [[ -f "$ROOT/brand/icon/${size}.png" ]]; then
    install -Dm644 "$ROOT/brand/icon/${size}.png" \
      "$DEB_STAGE/usr/share/icons/hicolor/${size}/apps/brasa.png"
  fi
done

cat > "$DEB_STAGE/usr/share/applications/brasa.desktop" <<'EOF'
[Desktop Entry]
Version=1.0
Type=Application
Name=Brasa
GenericName=Terminal
Comment=La terminal cálida para programar con tus agentes de IA
Exec=/opt/brasa/brasa %U
Icon=brasa
Terminal=false
Categories=System;TerminalEmulator;Development;
StartupWMClass=brasa
EOF

cat > "$DEB_STAGE/DEBIAN/control" <<EOF
Package: brasa
Version: $VERSION
Section: devel
Priority: optional
Architecture: $DEB_ARCH
Depends: fontconfig, libegl1, libwayland-client0, libwayland-egl1, libx11-6, libxcb1, libxcursor1, libxi6, libxkbcommon-x11-0, zlib1g
Recommends: libgl1-mesa-dri, yaru-icon-theme | adwaita-icon-theme-full
Maintainer: SifG22 <support@sifg.net>
Homepage: https://github.com/SifG22-Team/brasa
Description: Brasa, la terminal cálida para programar con agentes de IA
 Terminal rápida, gratuita, sin cuenta y sin telemetría, con bloques de
 comandos, lanzador multi-agente, panel Agent usage y 15 temas propios.
EOF

DEB_OUT="$DIST/Brasa-${VERSION}-linux-${DEB_ARCH}.deb"
fakeroot dpkg-deb --build "$DEB_STAGE" "$DEB_OUT"
rm -rf "$DEB_STAGE"
echo "Paquete .deb listo: $DEB_OUT"

# --- 2. Archivo portable .tar.gz (cualquier distribución Linux) ---
TAR_NAME="Brasa-${VERSION}-linux-${ARCH}"
TAR_STAGE="$DIST/$TAR_NAME"
rm -rf "$TAR_STAGE"
mkdir -p "$TAR_STAGE/resources"

install -m 755 "$BIN" "$TAR_STAGE/brasa"
strip "$TAR_STAGE/brasa" || true
cp -a "$ROOT/resources/bundled" "$TAR_STAGE/resources/bundled"
install -m 644 "$ROOT/brand/icon/256x256.png" "$TAR_STAGE/brasa.png"
install -m 644 "$ROOT/LICENSE-AGPL" "$TAR_STAGE/LICENSE-AGPL.txt"
install -m 644 "$ROOT/LICENSE-MIT" "$TAR_STAGE/LICENSE-MIT.txt"

TAR_OUT="$DIST/${TAR_NAME}.tar.gz"
tar -C "$DIST" -czf "$TAR_OUT" "$TAR_NAME"
rm -rf "$TAR_STAGE"
echo "Paquete .tar.gz listo: $TAR_OUT"
