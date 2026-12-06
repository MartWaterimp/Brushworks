#!/usr/bin/env bash
# Build Brushworks.app from the current sources.
#   scripts/bundle.sh             bump the build number, build, bundle into dist/
#   scripts/bundle.sh --no-bump   bundle with the current build number
#   scripts/bundle.sh --install   also copy the bundle into /Applications
set -euo pipefail
cd "$(dirname "$0")"/..

BUMP=1
INSTALL=0
for arg in "$@"; do
  case "$arg" in
    --no-bump) BUMP=0 ;;
    --install) INSTALL=1 ;;
    *) echo "unknown option: $arg" >&2; exit 1 ;;
  esac
done

if [ "$BUMP" = 1 ]; then
  scripts/bump-build.sh
fi

build=$(tr -dc '0-9' < build-number.txt)
echo "Building Brushworks build $build…"
BRUSHWORKS_BUILD="$build" cargo build --release

APP="dist/Brushworks.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
# macOS takes the application menu title from the executable name, so it must be
# capitalised ("Brushworks", not the cargo target "brushworks").
cp target/release/brushworks "$APP/Contents/MacOS/Brushworks"

# Icon: render the PNG logo into an .icns.
ICONSET="dist/AppIcon.iconset"
rm -rf "$ICONSET"
mkdir -p "$ICONSET"
for size in 16 32 128 256 512; do
  sips -z $size $size assets/appicon.png --out "$ICONSET/icon_${size}x${size}.png" >/dev/null
  double=$((size * 2))
  sips -z $double $double assets/appicon.png --out "$ICONSET/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/AppIcon.icns"
rm -rf "$ICONSET"

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key><string>Brushworks</string>
    <key>CFBundleDisplayName</key><string>Brushworks</string>
    <key>CFBundleIdentifier</key><string>com.martwaterimp.brushworks</string>
    <key>CFBundleExecutable</key><string>Brushworks</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>0.1.0</string>
    <key>CFBundleVersion</key><string>$build</string>
    <key>CFBundleIconFile</key><string>AppIcon</string>
    <key>LSMinimumSystemVersion</key><string>14.0</string>
    <key>LSApplicationCategoryType</key><string>public.app-category.graphics-design</string>
    <key>NSHighResolutionCapable</key><true/>
    <key>CFBundleDocumentTypes</key>
    <array>
        <dict>
            <key>CFBundleTypeName</key><string>Brushworks Project</string>
            <key>CFBundleTypeRole</key><string>Editor</string>
            <key>LSHandlerRank</key><string>Owner</string>
            <key>CFBundleTypeExtensions</key><array><string>bwp</string></array>
        </dict>
        <dict>
            <key>CFBundleTypeName</key><string>Paint.NET Image</string>
            <key>CFBundleTypeRole</key><string>Viewer</string>
            <key>LSHandlerRank</key><string>Alternate</string>
            <key>CFBundleTypeExtensions</key><array><string>pdn</string></array>
        </dict>
        <dict>
            <key>CFBundleTypeName</key><string>Image</string>
            <key>CFBundleTypeRole</key><string>Editor</string>
            <key>LSHandlerRank</key><string>Alternate</string>
            <key>CFBundleTypeExtensions</key>
            <array><string>png</string><string>jpg</string><string>jpeg</string><string>gif</string><string>bmp</string><string>tif</string><string>tiff</string><string>webp</string></array>
        </dict>
    </array>
</dict>
</plist>
PLIST

codesign --force --deep --sign - "$APP" >/dev/null 2>&1 || true
echo "Built $APP (build $build)"

if [ "$INSTALL" = 1 ]; then
  # Replace rather than merge, so a renamed executable leaves no stale copy behind.
  rm -rf /Applications/Brushworks.app
  ditto "$APP" /Applications/Brushworks.app
  lsregister=/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister
  [ -x "$lsregister" ] && "$lsregister" -f /Applications/Brushworks.app || true
  echo "Installed /Applications/Brushworks.app (build $build)"
fi
