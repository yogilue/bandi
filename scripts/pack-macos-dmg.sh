#!/usr/bin/env bash
# Packs a macOS .app bundle into a compressed disk image with an /Applications shortcut.
# usage: scripts/pack-macos-dmg.sh <path/to/Name.app> <out.dmg> <volume name>
#
# hdiutil's own size estimate for -srcfolder came out too small for the universal app on the
# GitHub macOS runner: every attempt stopped with "No space left on device" inside the mounted
# image. The image size is therefore given explicitly: the measured size of the contents plus
# head room, more on each retry. The last two attempts also ask for HFS+, whose overhead is
# small and predictable.
# Written for the bash 3.2 that ships with macOS.
set -euo pipefail

app_path="${1:?usage: pack-macos-dmg.sh <app> <out.dmg> <volume name>}"
dmg_out="${2:?usage: pack-macos-dmg.sh <app> <out.dmg> <volume name>}"
volname="${3:?usage: pack-macos-dmg.sh <app> <out.dmg> <volume name>}"

if [ ! -d "$app_path" ]; then
  echo "app bundle not found: $app_path" >&2
  exit 1
fi
app_name=$(basename "$app_path")

stage=$(mktemp -d "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/dmg-stage.XXXXXX")
trap 'rm -rf "$stage"' EXIT
cp -R "$app_path" "$stage/$app_name"
ln -s /Applications "$stage/Applications"
touch "$stage/.metadata_never_index"
mkdir -p "$(dirname "$dmg_out")"

stage_kb=$(du -sk "$stage" | cut -f1)
for attempt in 1 2 3 4 5; do
  # 1.4x, 1.6x, 1.8x ... of the contents, plus 50 MB
  size_kb=$(( stage_kb * (12 + attempt * 2) / 10 + 51200 ))
  rm -f "$dmg_out"
  if [ "$attempt" -le 3 ]; then
    echo "attempt $attempt: contents ${stage_kb} KB, image ${size_kb} KB, default filesystem"
    if hdiutil create -volname "$volname" -srcfolder "$stage" -size "${size_kb}k" \
      -ov -format UDZO "$dmg_out"; then
      break
    fi
  else
    echo "attempt $attempt: contents ${stage_kb} KB, image ${size_kb} KB, HFS+"
    if hdiutil create -volname "$volname" -srcfolder "$stage" -size "${size_kb}k" -fs HFS+ \
      -ov -format UDZO "$dmg_out"; then
      break
    fi
  fi
  echo "hdiutil create failed on attempt $attempt" >&2
  df -h "$stage" >&2 || true
  rm -f "$dmg_out"
  if [ "$attempt" -eq 5 ]; then
    echo "Failed to create $dmg_out after 5 attempts" >&2
    exit 1
  fi
  sleep 5
done

hdiutil verify "$dmg_out"
ls -l "$dmg_out"
