#!/usr/bin/env bash
set -euo pipefail

# Package a clean Linux/AMD release tarball from built binaries and verify that
# every required shader-replace companion file (.dxil, .views, .interface) and
# icon.png is included, with zero game files or proprietary SDK DLLs.

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd -P)"

VERSION="${1:-}"
if [[ -z "$VERSION" ]]; then
  VERSION="$(sed -n 's/^version = "\([^"]*\)"/\1/p' "$REPO_ROOT/launcher/src-tauri/Cargo.toml" | head -n 1)"
fi
if [[ -z "$VERSION" ]]; then
  printf 'error: could not determine version (pass e.g. 0.7.0 as $1).\n' >&2
  exit 1
fi

VODKA_EXE="$REPO_ROOT/target/x86_64-pc-windows-msvc/release/vodka.exe"
LAUNCHER_BIN="$REPO_ROOT/launcher/src-tauri/target/release/larp-launcher"
SHADER_DIR="$REPO_ROOT/target/shader-replace"
ICON_FILE="$REPO_ROOT/launcher/src-tauri/icons/icon.png"

for req in "$VODKA_EXE" "$LAUNCHER_BIN" "$ICON_FILE"; do
  if [[ ! -f "$req" ]]; then
    printf 'error: missing required build artifact: %s\n' "$req" >&2
    exit 1
  fi
done
if [[ ! -d "$SHADER_DIR" ]]; then
  printf 'error: missing shader-replace directory: %s\n' "$SHADER_DIR" >&2
  exit 1
fi

PKG_NAME="vodka-v${VERSION}-linux-amd"
DIST_DIR="$REPO_ROOT/dist"
STAGE_DIR="$DIST_DIR/$PKG_NAME"
TARBALL="$DIST_DIR/${PKG_NAME}.tar.gz"
CHECKSUMS="$DIST_DIR/SHA256SUMS.txt"

rm -rf "$STAGE_DIR" "$TARBALL" "$CHECKSUMS"
mkdir -p "$STAGE_DIR/shader-replace" "$STAGE_DIR/linux"

cp "$VODKA_EXE" "$STAGE_DIR/vodka.exe"
cp "$LAUNCHER_BIN" "$STAGE_DIR/vodka-launcher"
cp -a "$SHADER_DIR/." "$STAGE_DIR/shader-replace/"
cp "$REPO_ROOT/linux/"*.sh "$STAGE_DIR/linux/"
cp "$ICON_FILE" "$STAGE_DIR/icon.png"
[[ -f "$REPO_ROOT/README-LINUX-AMD.md" ]] && cp "$REPO_ROOT/README-LINUX-AMD.md" "$STAGE_DIR/"
[[ -f "$REPO_ROOT/LICENSE" ]] && cp "$REPO_ROOT/LICENSE" "$STAGE_DIR/"
chmod 755 "$STAGE_DIR/vodka-launcher" "$STAGE_DIR/linux/"*.sh

# Hard verification: never ship a tarball missing .views/.interface/promoted sidecars or leaking DLLs.
DXIL_COUNT="$(find "$STAGE_DIR/shader-replace" -maxdepth 1 -name '*.dxil' | wc -l)"
VIEWS_COUNT="$(find "$STAGE_DIR/shader-replace" -maxdepth 1 -name '*.views' | wc -l)"
IFACE_COUNT="$(find "$STAGE_DIR/shader-replace" -maxdepth 1 -name '*.interface' | wc -l)"
CBVS_COUNT="$(find "$STAGE_DIR/shader-replace" -maxdepth 1 -name '*.cbvs' | wc -l)"
SRVS_COUNT="$(find "$STAGE_DIR/shader-replace" -maxdepth 1 -name '*.srvs' | wc -l)"
TSRVS_COUNT="$(find "$STAGE_DIR/shader-replace" -maxdepth 1 -name '*.tsrvs' | wc -l)"
TUAVS_COUNT="$(find "$STAGE_DIR/shader-replace" -maxdepth 1 -name '*.tuavs' | wc -l)"
FORBIDDEN="$(find "$STAGE_DIR" -type f \( -iname '*.dll' -o -iname '*.rpf' \) | wc -l)"

if (( DXIL_COUNT < 90 || VIEWS_COUNT < 60 || IFACE_COUNT < 4 || CBVS_COUNT < 4 || SRVS_COUNT < 4 || TSRVS_COUNT < 4 || TUAVS_COUNT < 4 )); then
  printf 'error: incomplete shader-replace bundle (dxil=%s, views=%s, interface=%s, cbvs=%s, srvs=%s, tsrvs=%s, tuavs=%s)\n' \
    "$DXIL_COUNT" "$VIEWS_COUNT" "$IFACE_COUNT" "$CBVS_COUNT" "$SRVS_COUNT" "$TSRVS_COUNT" "$TUAVS_COUNT" >&2
  exit 1
fi
if (( FORBIDDEN > 0 )); then
  printf 'error: forbidden .dll or .rpf files found in release staging dir\n' >&2
  exit 1
fi
# Never ship this machine's paths (home folder, user name): build with
# linux/build.sh and linux/install.sh, which remap them.
# (One path stays on purpose: larp-core's policy names the source tree it was
# built from, so game data is never written inside it.)
for bin in "$STAGE_DIR/vodka.exe" "$STAGE_DIR/vodka-launcher"; do
  LEAKS="$( (grep -a -o -F "$HOME/" "$bin" | wc -l) || true)"
  POLICY="$( (grep -a -o -F "$REPO_ROOT/crates/larp-core" "$bin" | wc -l) || true)"
  LEAKS=$(( LEAKS - POLICY ))
  if (( LEAKS > 0 )); then
    printf 'error: %s contains %s copies of local paths under %s; rebuild with linux/build.sh / linux/install.sh\n' \
      "$(basename "$bin")" "$LEAKS" "$HOME" >&2
    exit 1
  fi
done

tar -czf "$TARBALL" -C "$DIST_DIR" "$PKG_NAME"
(cd "$DIST_DIR" && sha256sum "${PKG_NAME}.tar.gz" > "$CHECKSUMS")

printf 'Packaged: %s\n' "$TARBALL"
printf '  shaders: dxil=%s, views=%s, interface=%s\n' "$DXIL_COUNT" "$VIEWS_COUNT" "$IFACE_COUNT"
cat "$CHECKSUMS"
