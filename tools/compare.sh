#!/usr/bin/env bash
set -euo pipefail
usage() {
  echo "usage: tools/compare.sh <ours.png> <ref.png> <out.png> [--ours-crop WxH+X+Y] [--ref-crop WxH+X+Y] [--blur R]"
  exit 2
}
[ $# -ge 3 ] || usage
ours="$1"; ref="$2"; out="$3"; shift 3
ours_crop=""; ref_crop=""; blur=0
while [ $# -gt 0 ]; do
  case "$1" in
    --ours-crop) ours_crop="$2"; shift 2 ;;
    --ref-crop) ref_crop="$2"; shift 2 ;;
    --blur) blur="$2"; shift 2 ;;
    *) usage ;;
  esac
done
for tool in convert compare identify; do
  command -v "$tool" >/dev/null || { echo "compare.sh needs ImageMagick ($tool)"; exit 1; }
done
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
convert "$ref" ${ref_crop:+-crop "$ref_crop"} +repage -alpha off "$work/ref.png"
size="$(identify -format '%wx%h' "$work/ref.png")"
convert "$ours" ${ours_crop:+-crop "$ours_crop"} +repage -alpha off -resize "$size!" "$work/ours.png"
convert "$work/ours.png" -blur "0x$blur" "$work/ours-b.png"
convert "$work/ref.png" -blur "0x$blur" "$work/ref-b.png"
rmse="$(compare -metric RMSE "$work/ours-b.png" "$work/ref-b.png" null: 2>&1 || true)"
convert "$work/ours-b.png" "$work/ref-b.png" -compose difference -composite -auto-level "$work/diff.png"
convert "$work/ours.png" "$work/ref.png" "$work/diff.png" +append "$out"
echo "$out: ours | reference | difference (blur $blur)"
echo "RMSE $rmse"
