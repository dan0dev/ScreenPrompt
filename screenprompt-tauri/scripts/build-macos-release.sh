#!/bin/bash
# MIT License - Copyright (c) 2026 ScreenPrompt Contributors
#
# macOS (experimental) release build: a universal app (Apple silicon + Intel), ad-hoc
# signed (no Apple Developer ID yet, so it isn't notarized), in a .dmg with an
# Applications shortcut. Run on a Mac from main, after the version bump:
#
#   cd screenprompt-tauri && ./scripts/build-macos-release.sh
#
# Writes src-tauri/target/release-macos/ScreenPrompt_<version>_universal.dmg
set -euo pipefail
cd "$(dirname "$0")/.."

VERSION=$(node -p "require('./src-tauri/tauri.conf.json').version")
for file in package.json; do
  v=$(node -p "require('./$file').version")
  [ "$v" = "$VERSION" ] || { echo "Version mismatch: $file $v, tauri.conf.json $VERSION" >&2; exit 1; }
done
grep -q "^version = \"$VERSION\"" src-tauri/Cargo.toml || { echo "Version mismatch: Cargo.toml" >&2; exit 1; }

# Both architectures for the pinned toolchain (rust-toolchain.toml)
(cd src-tauri && rustup target add aarch64-apple-darwin x86_64-apple-darwin >/dev/null)

# "-" = ad-hoc signature. Clear any notarization credentials so none are used by accident.
APPLE_SIGNING_IDENTITY="-" APPLE_ID="" APPLE_API_KEY="" \
  npx tauri build --target universal-apple-darwin --bundles app

APP=src-tauri/target/universal-apple-darwin/release/bundle/macos/ScreenPrompt.app
codesign --verify --deep --strict "$APP"
ARCHS=$(lipo -archs "$APP/Contents/MacOS/screenprompt")
case "$ARCHS" in *x86_64*arm64*|*arm64*x86_64*) ;; *) echo "Not universal: $ARCHS" >&2; exit 1;; esac
SHORT=$(/usr/libexec/PlistBuddy -c "Print CFBundleShortVersionString" "$APP/Contents/Info.plist")
[ "$SHORT" = "$VERSION" ] || { echo "Bundle version $SHORT, expected $VERSION" >&2; exit 1; }

OUT=src-tauri/target/release-macos
STAGE="$OUT/dmg"
DMG="$OUT/ScreenPrompt_${VERSION}_universal.dmg"
rm -rf "$STAGE" "$DMG"
mkdir -p "$STAGE"
ditto "$APP" "$STAGE/ScreenPrompt.app"
ln -s /Applications "$STAGE/Applications"
hdiutil create -volname "ScreenPrompt $VERSION" -srcfolder "$STAGE" -ov -format UDZO "$DMG" >/dev/null
rm -rf "$STAGE"
hdiutil verify "$DMG" >/dev/null

echo "Built $DMG ($ARCHS, $(du -h "$DMG" | cut -f1))"
shasum -a 256 "$DMG"
