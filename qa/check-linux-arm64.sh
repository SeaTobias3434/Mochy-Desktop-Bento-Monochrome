#!/usr/bin/env bash
set -euo pipefail
mkdir -p evidence
exec > >(tee evidence/startup.log) 2>&1
deb=qa/mochy_1.0.9-14_arm64.deb
sha256sum "$deb" | tee evidence/package.sha256
grep -F '9db36bb74230e6ea0ae15b838b6721f37dd3ed44c16472d11ae4951514a8e0ed' evidence/package.sha256
test "$(uname -m)" = aarch64
. /etc/os-release
echo "$PRETTY_NAME"
sudo apt-get update -q
sudo apt-get install -y --no-install-recommends "./$deb" mesa-vulkan-drivers xvfb xauth xdotool openbox scrot
dpkg-query -W -f='${Package} ${Version} ${Architecture} ${db:Status-Status}\n' mochy
ldd /usr/bin/mochy | tee evidence/libraries.txt
! grep -F 'not found' evidence/libraries.txt
export MOCHY_DATA_DIR
MOCHY_DATA_DIR=$(mktemp -d)
xvfb-run -a -s '-screen 0 1280x800x24' bash -euc '
  openbox >evidence/openbox.log 2>&1 &
  mochy --backend vulkan --software >evidence/player.log 2>&1 &
  player=$!
  trap "kill $player 2>/dev/null || true" EXIT
  window=$(timeout 45 xdotool search --sync --onlyvisible --name "^Mochy$")
  xdotool getwindowgeometry "$window"
  sleep 3
  kill -0 "$player"
  scrot evidence/window.png
'
