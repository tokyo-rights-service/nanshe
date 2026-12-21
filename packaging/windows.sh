#!/usr/bin/env bash
# Run at the repository root on the WSL cross-build host.
set -euo pipefail
case "${1:-}" in
  arm64) target=aarch64-pc-windows-gnullvm ;;
  x64)   target=x86_64-pc-windows-gnullvm ;;
  *) echo "Usage: $0 arm64|x64" >&2; exit 2 ;;
esac
version=$(awk -F '"' '/^version = / {print $2; exit}' Cargo.toml)
[[ $version =~ ^([0-9]+\.[0-9]+\.[0-9]+)(-preview\.([0-9]+))?$ ]]
numeric="${BASH_REMATCH[1]}.${BASH_REMATCH[3]:-0}"
out="$PWD/builds/$version"
mkdir -p "$out"
stage=$(mktemp -d "$out/.stage.XXXXXXXX")
trap 'rm -rf "$stage"' EXIT
cargo build --locked --release --bin nanshe --target "$target" \
    --message-format=json-render-diagnostics > "$stage/build.jsonl"
python3 - "$stage" <<'PY'
import json, shutil, sys
from pathlib import Path
stage = Path(sys.argv[1])
for line in (stage / 'build.jsonl').read_text().splitlines():
    item = json.loads(line)
    if item['reason'] == 'compiler-artifact' and item.get('executable') and item['target']['name'] == 'nanshe':
        shutil.copyfile(item['executable'], stage / 'nanshe.exe')
    if item['reason'] == 'build-script-executed':
        ico = Path(item['out_dir']) / 'nanshe.ico'
        if ico.is_file():
            shutil.copyfile(ico, stage / ico.name)
PY
cp LICENSE ARTWORK.md "$stage/"
NANSHE_PUBLIC_RELEASE=1 python3 tools/notices.py "$target" --output "$stage/THIRD-PARTY-NOTICES.txt" "${@:2}"
test -s "$stage/THIRD-PARTY-NOTICES.txt"
name="nanshe-$version-windows-$1-setup.exe"
makensis -V2 "-DARCH=$1" "-DVERSION=$version" "-DNUMERIC_VERSION=$numeric" \
  "-DPAYLOAD=$stage" "-DOUTPUT=$stage/$name" packaging/nanshe.nsi
mv "$stage/$name" "$out/$name"
(cd "$out" && sha256sum "$name" | tee "$name.sha256")
