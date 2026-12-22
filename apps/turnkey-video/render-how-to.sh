#!/usr/bin/env bash
# Renders a how-to's video from its steps: the HowTo composition (src/HowTo.tsx) fed the steps
# Cloud Admin › Content › Guides gives as JSON ("Make a video from this how-to", "Download the
# steps", which is the hub's `content_video_props`).
#
#   apps/turnkey-video/render-how-to.sh how-to.json [out/<slug>.mp4]
#
# The output defaults to the `file` the steps name (out/<slug>.mp4). Then attach it to the how-to
# in Cloud Admin: upload it to YouTube and give its id under Video, or put the file in the site
# directory's assets/ (MP4, at most 16 MB), name it in site.json's assets.media, and choose it as
# the how-to's video file. Tick "Made from a how-to's steps".
#
# This runs on a computer with Node 22, never in CI and never on the server. Remotion downloads its
# own Chromium unless one is found: set REMOTION_BROWSER, or have Playwright's headless shell
# installed (as render.sh does).
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
props="${1:?give the steps: render-how-to.sh how-to.json [out/<slug>.mp4]}"
props="$(cd "$(dirname "$props")" && pwd)/$(basename "$props")"
file="${2:-$(node -e 'process.stdout.write(JSON.parse(require("fs").readFileSync(process.argv[1], "utf8")).file || "out/how-to.mp4")' "$props")}"
cd "$here"
mkdir -p "$(dirname "$file")"
npm ci --no-audit --no-fund
browser="${REMOTION_BROWSER:-}"
if [ -z "$browser" ]; then
  for dir in "${PLAYWRIGHT_BROWSERS_PATH:-}" "$HOME/.cache/ms-playwright" /opt/pw-browsers; do
    [ -n "$dir" ] || continue
    found="$(ls -d "$dir"/chromium_headless_shell-*/chrome-linux/headless_shell 2>/dev/null | sort | tail -n 1 || true)"
    if [ -n "$found" ]; then browser="$found"; break; fi
  done
fi
args=()
if [ -n "$browser" ]; then args+=(--browser-executable "$browser"); fi
# --props takes a file: an inline JSON string does not survive a Windows shell (Remotion's docs).
npx remotion render src/index.ts HowTo "$file" --props="$props" --codec h264 --crf "${CRF:-18}" \
  --pixel-format yuv420p --image-format png --color-space bt709 --overwrite "${args[@]}"
ls -l "$file"
