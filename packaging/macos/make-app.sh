#!/bin/sh
# Wraps a release build of mthreads in a macOS app bundle.
#   ./packaging/macos/make-app.sh target/release/mthreads 0.3.0 out/
# creates out/mThreads.app (with icon and Info.plist) and signs it ad hoc, which
# Apple Silicon Macs require before they run an app. It is not notarized, so on first
# launch macOS asks the user to allow it (see the README).
set -eu

BIN="$1"
VERSION="$2"
OUT="$3"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
APP="$OUT/mThreads.app"

rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$BIN" "$APP/Contents/MacOS/mthreads"
chmod +x "$APP/Contents/MacOS/mthreads"

# Icon: every size macOS asks for, made from assets/icon.png.
ICONSET="$(mktemp -d)/AppIcon.iconset"
mkdir -p "$ICONSET"
for size in 16 32 128 256 512; do
    sips -z "$size" "$size" "$ROOT/assets/icon.png" --out "$ICONSET/icon_${size}x${size}.png" >/dev/null
    double=$((size * 2))
    sips -z "$double" "$double" "$ROOT/assets/icon.png" --out "$ICONSET/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/AppIcon.icns"
rm -rf "$(dirname "$ICONSET")"

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key>
    <string>mThreads</string>
    <key>CFBundleDisplayName</key>
    <string>mThreads</string>
    <key>CFBundleIdentifier</key>
    <string>io.github.dipanshwave.mthreads</string>
    <key>CFBundleExecutable</key>
    <string>mthreads</string>
    <key>CFBundleIconFile</key>
    <string>AppIcon</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>$VERSION</string>
    <key>CFBundleVersion</key>
    <string>$VERSION</string>
    <key>LSMinimumSystemVersion</key>
    <string>11.0</string>
    <key>LSApplicationCategoryType</key>
    <string>public.app-category.utilities</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>NSHumanReadableCopyright</key>
    <string>The mThreads contributors. MIT OR Apache-2.0.</string>
</dict>
</plist>
PLIST

codesign --force --deep --sign - "$APP"
echo "Made $APP (version $VERSION)"
