#!/usr/bin/env bash
set -euo pipefail
node film/score.cjs
ffmpeg -v error -y -i film/tmp/picture.mp4 -f f32le -ar 48000 -ac 2 -i film/tmp/score.f32 -map 0:v -map 1:a -c:v copy -af 'loudnorm=I=-16:LRA=9:TP=-1.5' -ar 48000 -c:a aac -b:a 192k -movflags +faststart -metadata title="Discourse Cortex | Can you edit an agent's memory?" film/discourse-cortex.mp4
ffprobe -v error -show_entries stream=codec_name,width,height,r_frame_rate,duration,nb_frames -of compact film/discourse-cortex.mp4
