#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
export MACOSX_DEPLOYMENT_TARGET=13.0
cargo build --locked --release -p paperbak-gui
version=$(sed -n 's/^version *= *"\([^"]*\)".*/\1/p' crates/gui/Cargo.toml)
test -n "$version"
app="dist/PaperBak.app"
sign=(--force --sign "${PAPERBAK_SIGN_IDENTITY:--}")
if [[ -n "${PAPERBAK_SIGN_IDENTITY:-}" ]]; then
    sign+=(--options runtime --timestamp)
fi
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
xcrun clang -O2 -DPAPERBAK_WORKER crates/gui/src/preview.c -framework CoreGraphics -framework CoreFoundation -o "$app/Contents/MacOS/paperbak-render.new"
codesign "${sign[@]}" --identifier local.paperbak.desktop.render "$app/Contents/MacOS/paperbak-render.new"
mv -f "$app/Contents/MacOS/paperbak-render.new" "$app/Contents/MacOS/paperbak-render"
cp crates/gui/PaperBak.icns "$app/Contents/Resources/PaperBak.icns"
cp target/release/paperbak-gui "$app/Contents/MacOS/PaperBak.new"
mv -f "$app/Contents/MacOS/PaperBak.new" "$app/Contents/MacOS/PaperBak"
cp crates/gui/fonts/OFL.txt crates/core/fonts/LICENSE_LIBERATION "$app/Contents/Resources/"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
<key>CFBundleExecutable</key><string>PaperBak</string>
<key>CFBundleName</key><string>PaperBak</string>
<key>CFBundleDisplayName</key><string>PaperBak</string>
<key>CFBundleIdentifier</key><string>local.paperbak.desktop</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>$version</string>
<key>CFBundleVersion</key><string>3</string>
<key>CFBundleIconFile</key><string>PaperBak</string>
<key>CFBundleDevelopmentRegion</key><string>ru</string>
<key>LSMinimumSystemVersion</key><string>13.0</string>
<key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
plutil -lint "$app/Contents/Info.plist"
codesign "${sign[@]}" "$app"
codesign --verify --strict --deep "$app"
echo "$PWD/$app"
