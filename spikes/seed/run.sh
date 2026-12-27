#!/bin/sh
# Builds, then everything README.md quotes: `sh run.sh`. The recordings
# are private and are left out where they are missing.
D=${DATA:-C:/Users/andrew/data}
AV="$D/avp/AVP_Dataset/Personal/Participant_1"
V=$D/vocalset/FULL/female1/long_tones/forte
cargo build -q --release --bins 2>/dev/null || cargo build --release --bins
B=target/release
$B/reach > target/reach.txt &
(for n in aftersound drip-feed fall-in inrush kindling quench roshambo well-timed wound-bells; do $B/line-$n; done | $B/line > target/line.txt) &
set -- \
  "guitar=$D/egfxset/Clean/Bridge/5-0.wav@0+2" \
  "sung=$(ls $V/*_a.wav | head -1)@0.5+1.5" \
  "mouth-snare=$AV/P1_Snare_Personal.wav@0.03+0.16" \
  "mouth-kick=$AV/P1_Kick_Personal.wav@0+0.4" \
  "ding=C:/Windows/Media/Windows Ding.wav@0+1.5"
$B/fall-in-cast target/heard "$@" > target/fall-in.txt &
$B/look target/heard "$@"
wait
echo; cat target/reach.txt target/line.txt target/fall-in.txt
