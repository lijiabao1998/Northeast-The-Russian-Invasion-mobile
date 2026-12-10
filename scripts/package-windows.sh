#!/usr/bin/env bash
# Pack the Windows build into one zip: northeast.exe with the data and assets it
# reads beside it (sim::data_dir looks next to the program first), net_bot.exe,
# and a note on how to start it.
#   scripts/package-windows.sh <folder with northeast.exe> <out.zip>
set -euo pipefail
cd "$(dirname "$0")/.."
bin="$1"
zip_out="$2"
stage="target/windows-package/Northeast"
rm -rf "target/windows-package"
mkdir -p "$stage"
cp "$bin/northeast.exe" "$stage/"
if [ -f "$bin/net_bot.exe" ]; then
  cp "$bin/net_bot.exe" "$stage/"
fi
git ls-files data | grep -vE '^data/heihe/(overpass|import_report)\.json$' | while read -r f; do
  mkdir -p "$stage/$(dirname "$f")"
  cp "$f" "$stage/$f"
done
git ls-files assets | while read -r f; do
  mkdir -p "$stage/$(dirname "$f")"
  cp "$f" "$stage/$f"
done
cat > "$stage/README.txt" <<'EOF'
东北：俄罗斯入侵 · Windows 版

双击 northeast.exe 开始。存档在这个文件夹的 saves 里。

联机：开始菜单 → 联机（同一 Wi-Fi · 手机热点）。电脑和手机（同一个版本的 APK）
连上同一个 Wi-Fi 或同一个手机热点就能一起玩，最多 4 人。
第一次建立房间时 Windows 防火墙会问要不要允许，请勾上「专用网络」并允许；
不允许的话别人连不进来（你去加入别人还是可以的）。

这是开发版，没有数字签名：Windows 可能提示「已保护你的电脑」，
点「更多信息」→「仍要运行」。
EOF
# CRLF for Notepad.
sed -i 's/$/\r/' "$stage/README.txt"
rm -f "$zip_out"
if command -v 7z > /dev/null; then
  (cd target/windows-package && 7z a -tzip -mx=7 "$OLDPWD/$zip_out" Northeast > /dev/null)
else
  (cd target/windows-package && zip -qr -9 "$OLDPWD/$zip_out" Northeast)
fi
ls -l "$zip_out"
