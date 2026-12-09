#!/usr/bin/env bash
# Stage what the game reads into target/apk-assets, which Gradle packs as the
# APK's assets (android/app/build.gradle):
#   data/...            the rules' data (minus the raw OpenStreetMap download)
#   fonts/..., audio/...  at the root, where Bevy's asset server reads on Android
#   northeast-files.txt a build stamp, then every file above; crates/mobile reads it
#                        to copy the files into the app's own folder on first start.
set -euo pipefail
cd "$(dirname "$0")/.."
out=target/apk-assets
rm -rf "$out"
mkdir -p "$out"
list="$out/northeast-files.txt"
echo "$(git rev-parse --short HEAD 2>/dev/null || echo local)-$(date -u +%Y%m%d%H%M%S)" > "$list"
git ls-files data | grep -vE '^data/heihe/(overpass|import_report)\.json$' | while read -r f; do
  mkdir -p "$out/$(dirname "$f")"
  cp "$f" "$out/$f"
  echo "$f" >> "$list"
done
git ls-files assets | while read -r f; do
  rel="${f#assets/}"
  mkdir -p "$out/$(dirname "$rel")"
  cp "$f" "$out/$rel"
  echo "$rel" >> "$list"
done
echo "staged $(( $(wc -l < "$list") - 1 )) files ($(du -sh "$out" | cut -f1)) into $out"
