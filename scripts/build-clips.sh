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
  # The kitten: made with Higgsfield from one photo on a green background (assets/ai/).
  # Same crop (1080x640, feet on the bottom edge) for every clip, so poses never jump.
  # "xloop:0.3" = loops by cross-fading the last 0.3 s into the first 0.3 s.
  # walk: a steady side-on walk (cat-walk2-ai.mp4), cropped a little wider because this cat is larger in frame.
  "sit|../ai/cat-walk-ai.mp4|0x27A957|9.4|10.9|1080:640:100:24|pingpong|0.45|0.07:0.04"
  "sitdown|../ai/cat-walk-ai.mp4|0x27A957|5.95|8.9|1080:640:100:24|once|0.45|0.07:0.04"
  "walk|../ai/cat-walk2-ai.mp4|0x27A957|4.167|5.458|1160:688:0:0|once|0.419|0.07:0.04"
  "groom|../ai/cat-groom-ai.mp4|0x27A957|0.0|8.0|1080:640:100:24|once|0.45|0.07:0.04"
  # Play: rears up and bats at a toy, then pounces. Faces right. Crop is the full frame height,
  # so the cat is a little smaller here; the app scales this clip up to match (style.css).
  "play|../ai/cat-play-ai.mp4|0x259F4F|0.0|8.0|1216:720:27:0|once|0.4001|0.07:0.04"
  # Rest: lies down as a loaf, eyes open, breathing ("lie" goes down once, "rise" is it backwards,
  # "rest" is the calm loop). Faces left in the footage; the app mirrors it.
  "lie|../ai/cat-rest-ai.mp4|0x2BAA5A|0.0|3.0|940:558:220:102|once|0.5172|0.07:0.04"
  "rise|../ai/cat-rest-ai.mp4|0x2BAA5A|0.0|3.0|940:558:220:102|reverse|0.5172|0.07:0.04"
  "rest|../ai/cat-rest-ai.mp4|0x2BAA5A|4.0|8.0|940:558:220:102|pingpong|0.5172|0.07:0.04"
  # Sleep (same kitten): sits, yawns, curls up ("settle"), then breathes ("sleep").
  # Faces left in the footage; the app mirrors it to match the way the cat is facing.
  "settle|../ai/cat-sleep2-ai.mp4|0x259F4F|0.0|6.2|1080:640:200:12|once|0.45|0.07:0.04"
  "sleep|../ai/cat-sleep2-ai.mp4|0x259F4F|6.2|8.0|1080:640:200:12|pingpong|0.45|0.07:0.04"
)

# Poses without their own footage reuse another clip (copied after building).
ALIASES=(watch:rest meow:rest pet:sit)

for spec in "${CLIPS[@]}"; do
  IFS='|' read -r name file key ss to crop mode SCALE keyopt <<<"$spec"
  sim=$KEY_SIM blend=$KEY_BLEND
  if [ -n "${keyopt:-}" ]; then sim=${keyopt%%:*} blend=${keyopt##*:}; fi
  # ./build-clips.sh sleep  -> build only that clip
  if [ -n "${1:-}" ] && [ "$name" != "$1" ]; then continue; fi
  pre="trim=start=$ss:end=$to,setpts=PTS-STARTPTS,fps=24,crop=$crop,format=yuv420p"
  post="chromakey=$key:$sim:$blend,despill=type=green:mix=0.6:expand=0.1,scale=trunc(iw*$SCALE/2)*2:trunc(ih*$SCALE/2)*2:flags=lanczos,format=yuva420p"
  if [ "$mode" = "pingpong" ]; then
    graph="[0:v]$pre,$post,split[f][r];[r]reverse,trim=start_frame=1,setpts=PTS-STARTPTS[rv];[f][rv]concat=n=2:v=1:a=0[v]"
  elif [ "$mode" = "reverse" ]; then
    graph="[0:v]$pre,reverse,$post[v]"
  elif [ "$mode" = "still" ]; then
    # One frame, held for 2 s (loops): the cat sits perfectly still.
    graph="[0:v]$pre,$post,trim=end_frame=1,loop=loop=47:size=1:start=0,setpts=N/24/TB[v]"
  elif [ "${mode%%:*}" = "xloop" ]; then
    ov=${mode##*:}; dur=$(awk -v a="$ss" -v b="$to" 'BEGIN{print b-a}')
    graph="[0:v]$pre,split=3[a][b][c];[a]trim=start=$ov:end=$(awk -v d="$dur" -v o="$ov" 'BEGIN{print d-o}'),setpts=PTS-STARTPTS[body];[b]trim=start=$(awk -v d="$dur" -v o="$ov" 'BEGIN{print d-o}'),setpts=PTS-STARTPTS[tail];[c]trim=end=$ov,setpts=PTS-STARTPTS[head];[tail][head]xfade=transition=fade:duration=$ov:offset=0[x];[body][x]concat=n=2:v=1:a=0,$post[v]"
  else
    graph="[0:v]$pre,$post[v]"
  fi

  echo "-> $name"
  ffmpeg -v error -y -i "$SRC/$file" -filter_complex "$graph" -map "[v]" -an \
    -c:v libvpx-vp9 -pix_fmt yuva420p -auto-alt-ref 0 -b:v 0 -crf 32 -row-mt 1 -deadline good \
    "$OUT/$name.webm"
  ffmpeg -v error -y -i "$SRC/$file" -filter_complex "$graph;[v]format=bgra[m]" -map "[m]" -an \
    -c:v hevc_videotoolbox -alpha_quality 1 -q:v 60 -tag:v hvc1 \
    "$OUT/$name.mov" || echo "   (HEVC alpha skipped: needs macOS VideoToolbox)"
done

if [ -z "${1:-}" ]; then
  for pair in "${ALIASES[@]}"; do
    cp "$OUT/${pair#*:}.webm" "$OUT/${pair%%:*}.webm"
    cp "$OUT/${pair#*:}.mov" "$OUT/${pair%%:*}.mov" 2>/dev/null || true
  done
fi

ls -la "$OUT"
