#!/usr/bin/env bash
# Developer disk image. Run from the project root on Apple silicon.
set -euo pipefail
[[ $(uname -s) == Darwin && $(uname -m) == arm64 ]] || { echo "Requires an Apple silicon Mac" >&2; exit 1; }
target=aarch64-apple-darwin
version=$(awk -F '"' '/^version = / {print $2; exit}' Cargo.toml)
short=${version%%-*}
build=${version##*.}
mkdir -p "builds/$version"
stage=$(mktemp -d "$PWD/builds/.mac.XXXXXXXX")
trap 'rm -rf "$stage"' EXIT
app="$stage/image/nanshe.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$stage/app.iconset"
cargo build --release --locked --target "$target" --message-format=json-render-diagnostics > "$stage/log.jsonl"
out=$(python3 - "$stage/log.jsonl" <<'PY'
import json, sys
for line in open(sys.argv[1]):
    msg=json.loads(line)
    if msg['reason']=='build-script-executed' and 'nanshe' in msg['package_id']:
        print(msg['out_dir'])
PY
)
[[ -n "$out" && -s "$out/nanshe.png" ]]
cp "${CARGO_TARGET_DIR:-target}/$target/release/nanshe" "$app/Contents/MacOS/"
cp LICENSE ARTWORK.md "$app/Contents/Resources/"
NANSHE_PUBLIC_RELEASE=1 python3 tools/notices.py "$target" --output "$app/Contents/Resources/THIRD-PARTY-NOTICES.txt"
for size in 16 32 128 256 512; do
    sips -z "$size" "$size" "$out/nanshe.png" --out "$stage/app.iconset/icon_${size}x$size.png" >/dev/null
    sips -z "$((size*2))" "$((size*2))" "$out/nanshe.png" --out "$stage/app.iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$stage/app.iconset" -o "$app/Contents/Resources/app.icns"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>tokyo.rights.nanshe</string>
<key>CFBundleName</key><string>nanshe</string>
<key>CFBundleExecutable</key><string>nanshe</string>
<key>CFBundleIconFile</key><string>app.icns</string>
<key>CFBundleShortVersionString</key><string>$short</string>
<key>CFBundleVersion</key><string>$build</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
plutil -lint "$app/Contents/Info.plist"
codesign --force --sign - "$app"
codesign --verify --strict "$app"
ln -s /Applications "$stage/image/Applications"
dest="builds/$version/nanshe-$version-macos-arm64.dmg"
hdiutil create -volname nanshe -srcfolder "$stage/image" -format UDZO "$dest"
hdiutil verify "$dest"
shasum -a 256 "$dest" > "$dest.sha256"
