#!/usr/bin/env bash
set -euo pipefail
arch=$1
mkdir -p evidence
exec > >(tee evidence/playback.log) 2>&1
dmg="packages/Mochy-Desktop-1.0.9-macos-$arch.dmg"
shasum -a 256 "$dmg" | tee evidence/package.sha256
case "$arch" in
  arm64) sha=90395fa64b7288ba071684dd066ef88dca89b3e1982ad8acff5bc8e13b4a6a89 ;;
  x86_64) sha=85d2050b74ee0ba74a434f015b9f9c2e85f7d561121272ae8e80d7eabb750f6a ;;
  *) exit 2 ;;
esac
grep -F "$sha" evidence/package.sha256
test "$(uname -m)" = "$arch"
sw_vers
system_profiler SPAudioDataType > evidence/audio-devices.txt
cat evidence/audio-devices.txt
temp=$(mktemp -d)
mount="$temp/image"
mkdir "$mount"
hdiutil attach -readonly -nobrowse -mountpoint "$mount" "$dmg"
trap 'hdiutil detach "$mount"' EXIT
app="$mount/Mochy.app"
bin="$app/Contents/MacOS/Mochy"
codesign --verify --deep --strict "$app"
lipo "$bin" -verify_arch "$arch"
export MOCHY_DATA_DIR="$temp/profile"
python3 qa/offline-tone.py "$MOCHY_DATA_DIR"
"$bin" --audio-check --tab downloads --backend metal | tee evidence/audio-check.txt
grep -E 'Downloaded audio played to [0-9]+\.[0-9]+s, silently' evidence/audio-check.txt
