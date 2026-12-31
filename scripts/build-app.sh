#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
INSTALL=0
if [[ "${1:-}" == "--install" ]]; then
  INSTALL=1
elif [[ $# -gt 0 ]]; then
  echo "Usage: $0 [--install]" >&2
  exit 2
fi
TARGET=aarch64-apple-darwin
export DEVELOPER_DIR="${DEVELOPER_DIR:-/Applications/Xcode.app/Contents/Developer}"
cargo build --release --lib --target "$TARGET"
APP="dist/HashLab.app"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
xcrun swiftc -swift-version 6 -O -parse-as-library -import-objc-header include/hashlab.h \
  Sources/HashLabApp.swift Sources/HashModel.swift Sources/ContentView.swift \
  -L "target/$TARGET/release" -lhashlab \
  -framework SwiftUI -framework AppKit -framework UniformTypeIdentifiers \
  -o "$APP/Contents/MacOS/HashLab"
cp assets/icon.icns "$APP/Contents/Resources/AppIcon.icns"
cat > "$APP/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>HashLab</string>
<key>CFBundleIconFile</key><string>AppIcon.icns</string>
<key>LSApplicationCategoryType</key><string>public.app-category.utilities</string>
<key>NSPrincipalClass</key><string>NSApplication</string>
<key>CFBundleIdentifier</key><string>ua.hashlab.app</string>
<key>CFBundleName</key><string>HashLab</string>
<key>CFBundleDisplayName</key><string>HashLab</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>1.1.0</string>
<key>CFBundleVersion</key><string>2</string>
<key>LSMinimumSystemVersion</key><string>12.0</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
printf 'APPL????' > "$APP/Contents/PkgInfo"
echo "Built $APP ($(file "$APP/Contents/MacOS/HashLab"))"
if [[ "$INSTALL" == "1" ]]; then
  ditto "$APP" "/Applications/HashLab.app"
  /System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister -f "/Applications/HashLab.app"
  echo "Installed and registered /Applications/HashLab.app"
fi
