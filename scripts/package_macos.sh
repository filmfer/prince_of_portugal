#!/bin/sh
# Builds "Prince of Portugal.app" (Apple Silicon) and packs it into a DMG in dist/.
set -e
cd "$(dirname "$0")/.."
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
cargo build --release
WORK=$(mktemp -d)
APP="$WORK/dmg/Prince of Portugal.app"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources" "$WORK/icon.iconset"
for s in 16 32 64 128 256 512; do
  sips -z $s $s assets/icon_1024.png --out "$WORK/icon.iconset/icon_${s}x${s}.png" >/dev/null
  sips -z $((s*2)) $((s*2)) assets/icon_1024.png --out "$WORK/icon.iconset/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$WORK/icon.iconset" -o "$APP/Contents/Resources/AppIcon.icns"
cp target/release/prince_of_portugal "$APP/Contents/MacOS/"
cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Prince of Portugal</string>
  <key>CFBundleDisplayName</key><string>Prince of Portugal</string>
  <key>CFBundleIdentifier</key><string>com.filmfer.princeofportugal</string>
  <key>CFBundleVersion</key><string>${VERSION%%-*}</string>
  <key>CFBundleShortVersionString</key><string>${VERSION}</string>
  <key>CFBundleExecutable</key><string>prince_of_portugal</string>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.action-games</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSHumanReadableCopyright</key><string>FilMFer - Game Division</string>
</dict>
</plist>
PLIST
codesign --force --deep -s - "$APP"
ln -s /Applications "$WORK/dmg/Applications"
mkdir -p dist
OUT="dist/Prince_of_Portugal-${VERSION}-macOS-AppleSilicon.dmg"
hdiutil create -quiet -volname "Prince of Portugal" -srcfolder "$WORK/dmg" -ov -format UDZO "$OUT"
rm -rf "$WORK"
echo "$OUT"
