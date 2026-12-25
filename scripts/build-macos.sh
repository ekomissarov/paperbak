#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
export MACOSX_DEPLOYMENT_TARGET=13.0
cargo build --locked --release -p paperbak-gui
app="dist/PaperBak.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp crates/gui/PaperBak.icns "$app/Contents/Resources/PaperBak.icns"
cp target/release/paperbak-gui "$app/Contents/MacOS/PaperBak.new"
mv -f "$app/Contents/MacOS/PaperBak.new" "$app/Contents/MacOS/PaperBak"
cp crates/core/fonts/LICENSE_LIBERATION "$app/Contents/Resources/"
cat > "$app/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
<key>CFBundleExecutable</key><string>PaperBak</string>
<key>CFBundleName</key><string>PaperBak</string>
<key>CFBundleDisplayName</key><string>PaperBak</string>
<key>CFBundleIdentifier</key><string>local.paperbak.desktop</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>0.1.0</string>
<key>CFBundleVersion</key><string>1</string>
<key>CFBundleIconFile</key><string>PaperBak</string>
<key>CFBundleDevelopmentRegion</key><string>ru</string>
<key>LSMinimumSystemVersion</key><string>13.0</string>
<key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
plutil -lint "$app/Contents/Info.plist"
codesign --force --sign - "$app"
codesign --verify --strict "$app"
echo "$PWD/$app"
