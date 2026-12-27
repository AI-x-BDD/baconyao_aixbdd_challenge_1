#!/bin/sh
# Builds "dist/Exam Simulator.app" for this Mac.
set -eu
cd "$(dirname "$0")"

cargo build --release --locked

app="dist/Exam Simulator.app"
rm -rf "$app"
mkdir -p "$app/Contents/MacOS"
cp target/release/exam-simulator "$app/Contents/MacOS/"
cat > "$app/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>Exam Simulator</string>
  <key>CFBundleIdentifier</key><string>io.github.ai-x-bdd.exam-simulator</string>
  <key>CFBundleExecutable</key><string>exam-simulator</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>0.1.0</string>
  <key>LSMinimumSystemVersion</key><string>15.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
codesign --force --sign - "$app"
echo "Built $PWD/$app"
