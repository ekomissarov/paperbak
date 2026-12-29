#!/bin/bash
# Package the signed Apple Silicon app produced by build-macos.sh.
set -euo pipefail
cd "$(dirname "$0")/../dist"
version=$(plutil -extract CFBundleShortVersionString raw PaperBak.app/Contents/Info.plist)
file="PaperBak-$version-macOS-arm64.dmg"
for exe in PaperBak paperbak-render; do
    lipo -verify_arch arm64 "PaperBak.app/Contents/MacOS/$exe"
done
codesign --verify --strict --deep PaperBak.app
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
mkdir "$work/image"
ditto PaperBak.app "$work/image/PaperBak.app"
ln -s /Applications "$work/image/Applications"
hdiutil create -volname "PaperBak $version" -srcfolder "$work/image" -format UDZO -fs HFS+ "$work/$file"
hdiutil verify "$work/$file"
mv "$work/$file" "$file"
shasum -a 256 "$file" > "$file.sha256"
