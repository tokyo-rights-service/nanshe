#!/usr/bin/env bash
# Build a local test image or sign a release candidate. Run from the project root on Apple silicon.
set -euo pipefail
[[ $(uname -s) == Darwin && $(uname -m) == arm64 ]] || { echo "Requires an Apple silicon Mac" >&2; exit 1; }
identity=-
if [[ $# == 2 && $1 == --sign && $2 == "Developer ID Application: "?* ]]; then
    identity=$2
elif [[ $# != 0 ]]; then
    echo "Usage: bash packaging/macos.sh [--sign 'Developer ID Application: Name (TEAMID)']" >&2
    exit 1
fi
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
<key>LSMinimumSystemVersion</key><string>13.0</string>
<key>CFBundleDevelopmentRegion</key><string>en</string>
<key>CFBundleLocalizations</key><array>
<string>en</string><string>ja</string><string>zh-Hans</string><string>ko</string>
</array>
<key>CFBundleDocumentTypes</key><array><dict>
<key>CFBundleTypeName</key><string>Delimited text</string>
<key>CFBundleTypeRole</key><string>Viewer</string>
<key>LSHandlerRank</key><string>Alternate</string>
<key>LSItemContentTypes</key><array>
<string>public.comma-separated-values-text</string>
<string>public.tab-separated-values-text</string>
<string>public.plain-text</string>
</array></dict></array>
</dict></plist>
PLIST
plutil -lint "$app/Contents/Info.plist"
if [[ $identity == - ]]; then
    codesign --force --sign - "$app"
else
    codesign --force --sign "$identity" --options runtime --timestamp "$app"
fi
codesign --verify --strict "$app"
ln -s /Applications "$stage/image/Applications"
name="nanshe-$version-macos-arm64"
if [[ $identity == - ]]; then
    name="$name-local"
fi
dest="builds/$version/$name.dmg"
[[ ! -e $dest && ! -e $dest.sha256 ]] || { echo "Output already exists: $dest or its checksum" >&2; exit 1; }
image="$stage/$name.dmg"
hdiutil create -volname nanshe -srcfolder "$stage/image" -fs HFS+ -format UDZO "$image"
if [[ $identity != - ]]; then
    codesign --sign "$identity" --timestamp "$image"
    codesign --verify --strict "$image"
fi
hdiutil verify "$image"
mv "$image" "$dest"
if [[ $identity == - ]]; then
    (cd "builds/$version" && shasum -a 256 "$name.dmg" > "$name.dmg.sha256")
    echo "Local testing only: $dest"
else
    echo "Signed. Notarization required: bash packaging/notarize.sh '$dest'"
fi
