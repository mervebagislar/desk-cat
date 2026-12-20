#!/usr/bin/env bash
# Turns the green-screen source clips into transparent looping cat clips.
#   WebM (VP9 + alpha)  -> used on Windows (WebView2 / Chromium)
#   MOV  (HEVC + alpha) -> used on macOS (WKWebView), for local testing
# Usage: scripts/build-clips.sh
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SRC="$ROOT/assets/source"
OUT="$ROOT/src/clips"
mkdir -p "$OUT"

KEY_SIM=0.13     # how close to the green a pixel must be to become transparent
KEY_BLEND=0.06   # soft edge for fur

# name | source file | key colour | start s | end s | crop w:h:x:y | mode (pingpong|once) | scale | [similarity:blend]
# Scales differ because the camera was closer in some clips; they keep the kitten one size on screen.
CLIPS=(
  "sit|kitten-sitting-117426.mp4|0x00D82F|0.0|9.0|880:720:560:160|pingpong|0.5"
  "watch|kitten-lying-lookup-117331.mp4|0x00DA30|2.84|4.84|1240:540:240:400|pingpong|0.5"
  "play|kitten-lying-lookup-117331.mp4|0x00DA30|5.0|8.5|1440:460:200:480|once|0.5"
  "rest|kitten-lying-116190.mp4|0x00DC48|0.0|1.27|1360:760:300:290|pingpong|0.4"
  # Same crop as "sit" so switching between them does not jump.
  "meow|kitten-sitting-117426.mp4|0x00D82F|5.95|7.15|880:720:560:160|once|0.5"
  "pet|kitten-sitting-117426.mp4|0x00D82F|5.05|5.6|880:720:560:160|pingpong|0.5"
  # AI-made from a frame of the sitting kitten (Higgsfield, Kling 4.5): a side-on walk.
  # 3.942-5.442 s is two strides whose first and last frames match, so it loops forward.
  # Its green is paler and tints the fur, so it needs a tighter key.
  "walk|../ai/kitten-walk-ai.mp4|0x7DDA70|3.942|5.442|1280:620:328:310|once|0.5|0.07:0.04"
  # AI-made too (Higgsfield, Kling 4.5): the kitten lies down, curls up and shuts its eyes.
  # "settle" plays once (sit -> curled up), then "sleep" breathes with eyes closed.
  # Same crop for both, so the hand-over at 4.6 s does not jump.
  "settle|../ai/kitten-sleep-ai.mp4|0x50D05C|1.7|4.6|520:380:90:30|once|1.0|0.12:0.05"
  "sleep|../ai/kitten-sleep-ai.mp4|0x50D05C|4.6|5.7|520:380:90:30|pingpong|1.0|0.12:0.05"
)

for spec in "${CLIPS[@]}"; do
  IFS='|' read -r name file key ss to crop mode SCALE keyopt <<<"$spec"
  sim=$KEY_SIM blend=$KEY_BLEND
  if [ -n "${keyopt:-}" ]; then sim=${keyopt%%:*} blend=${keyopt##*:}; fi
  # ./build-clips.sh sleep  -> build only that clip
  if [ -n "${1:-}" ] && [ "$name" != "$1" ]; then continue; fi
  base="trim=start=$ss:end=$to,setpts=PTS-STARTPTS,crop=$crop,format=yuv420p,chromakey=$key:$sim:$blend,despill=type=green:mix=0.6:expand=0.1,scale=trunc(iw*$SCALE/2)*2:trunc(ih*$SCALE/2)*2:flags=lanczos,format=yuva420p"
  if [ "$mode" = "pingpong" ]; then
    graph="[0:v]$base,split[f][r];[r]reverse,trim=start_frame=1,setpts=PTS-STARTPTS[rv];[f][rv]concat=n=2:v=1:a=0[v]"
  else
    graph="[0:v]$base[v]"
  fi

  echo "-> $name"
  ffmpeg -v error -y -i "$SRC/$file" -filter_complex "$graph" -map "[v]" -an \
    -c:v libvpx-vp9 -pix_fmt yuva420p -auto-alt-ref 0 -b:v 0 -crf 32 -row-mt 1 -deadline good \
    "$OUT/$name.webm"
  ffmpeg -v error -y -i "$SRC/$file" -filter_complex "$graph;[v]format=bgra[m]" -map "[m]" -an \
    -c:v hevc_videotoolbox -alpha_quality 1 -q:v 60 -tag:v hvc1 \
    "$OUT/$name.mov" || echo "   (HEVC alpha skipped: needs macOS VideoToolbox)"
done

ls -la "$OUT"
