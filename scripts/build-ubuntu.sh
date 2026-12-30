#!/usr/bin/env bash
# Native Ubuntu build. No root privileges are needed for packaging.
set -euo pipefail
cd "$(dirname "$0")/.."
arch=$(dpkg --print-architecture)
case "$arch" in
    amd64|arm64) ;;
    *) echo "Unsupported architecture: $arch" >&2; exit 1 ;;
esac
dest=${PAPERBAK_DIST_DIR:-"$PWD/dist"}
mkdir -p "$dest"
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
root="$work/pkg"
lib="$root/usr/lib/paperbak"
docs="$root/usr/share/doc/paperbak"
mkdir -p "$root/DEBIAN" "$root/usr/bin" "$lib" "$docs" "$work/debian"
chmod 755 "$root"

# Native builds get the worker from build.rs. For a cross build, supply
# the target binaries and build the Poppler worker on the destination OS.
if [[ -n "${PAPERBAK_BIN_DIR:-}" ]]; then
    bin=$(realpath "$PAPERBAK_BIN_DIR")
    ln -s "$bin/examples/icon" "$work/icon"
    for tool in paperbak paperbak-gui; do
        ln -s "$bin/$tool" "$work/$tool"
    done
    cc -O2 -Wall -Wextra -std=c11 -o "$work/paperbak-render" crates/gui/src/preview_linux.c \
        $(pkg-config --cflags --libs poppler-glib cairo)
else
    cargo build --locked --release --workspace --bins --example icon --message-format=json-render-diagnostics > "$work/build.json"
    python3 - "$work" <<'PYTHON'
import json, pathlib, sys
work = pathlib.Path(sys.argv[1])
for line in (work / "build.json").read_text().splitlines():
    item = json.loads(line)
    if item.get("executable"):
        name = item["target"]["name"]
        if name in ("paperbak", "paperbak-gui", "icon"):
            (work / name).symlink_to(item["executable"])
    if item["reason"] == "build-script-executed" and "paperbak-gui" in item["package_id"]:
        (work / "paperbak-render").symlink_to(pathlib.Path(item["out_dir"]) / "paperbak-render")
PYTHON
fi
version=$(sed -n 's/^version *= *"\([^"]*\)".*/\1/p' crates/gui/Cargo.toml)
dpkg --validate-version "$version"
case "$arch" in
    amd64) machine="Advanced Micro Devices X86-64" ;;
    arm64) machine="AArch64" ;;
esac
for tool in paperbak paperbak-gui paperbak-render; do
    if ! LC_ALL=C readelf -h "$work/$tool" | grep -Fq "$machine"; then
        echo "Invalid $arch executable: $tool" >&2
        exit 1
    fi
done
install -m755 "$work/paperbak" "$root/usr/bin/"
install -m755 "$work/paperbak-gui" "$work/paperbak-render" "$lib/"
ln -s ../lib/paperbak/paperbak-gui "$root/usr/bin/paperbak-gui"
"$work/icon" "$work/icons"
for n in 16 32 128 256 512; do
    size="${n}x${n}"
    install -Dm644 "$work/icons/icon_$size.png" "$root/usr/share/icons/hicolor/$size/apps/PaperBak.png"
done
install -Dm644 packaging/linux/PaperBak.desktop "$root/usr/share/applications/PaperBak.desktop"
install -m644 LICENSE LICENSE-CC0 FORMAT.md FORMAT.*.md "$docs/"
mkdir -p "$docs/docs/recovery"
install -m644 docs/recovery/PaperBak-v1.*.pdf "$docs/docs/recovery/"
install -Dm644 crates/core/fonts/LICENSE_LIBERATION "$docs/crates/core/fonts/LICENSE_LIBERATION"
install -Dm644 crates/core/vectors/protected-v1.txt "$docs/crates/core/vectors/protected-v1.txt"
install -Dm644 crates/core/src/archive.rs "$docs/crates/core/src/archive.rs"
install -Dm644 crates/gui/fonts/OFL.txt "$docs/crates/gui/fonts/OFL.txt"
cat LICENSE crates/core/fonts/LICENSE_LIBERATION crates/gui/fonts/OFL.txt > "$docs/copyright"

# Resolve distro-specific dependencies (including Ubuntu's t64 transition).
echo 'Source: paperbak' > "$work/debian/control"
deps=$(cd "$work" && dpkg-shlibdeps -O pkg/usr/bin/paperbak pkg/usr/lib/paperbak/*)
cat > "$root/DEBIAN/control" <<CONTROL
Package: paperbak
Version: $version
Architecture: $arch
Section: utils
Priority: optional
Maintainer: PaperBak <ekomissarov@users.noreply.github.com>
Homepage: https://github.com/ekomissarov/paperbak
Installed-Size: $(du -sk "$root/usr" | cut -f1)
Depends: ${deps#shlibs:Depends=}, libgl1, libegl1, libx11-6, libx11-xcb1, libxcursor1, libxi6, libxrandr2, libxkbcommon0, libxkbcommon-x11-0, libwayland-client0, libwayland-egl1, libwayland-cursor0, libdbus-1-3, xdg-utils, xdg-desktop-portal, xdg-desktop-portal-gtk | xdg-desktop-portal-backend
Description: Store files on A4 paper and recover them from scans
 Includes the desktop app, command-line tools, PDF renderer and
 the PaperBak v1 archive specification in ten languages.
CONTROL
file="paperbak_${version}_${arch}.deb"
dpkg-deb --root-owner-group -Zxz -z4 --build "$root" "$dest/$file"
(cd "$dest" && sha256sum "$file" > "$file.sha256")
