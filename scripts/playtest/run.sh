#!/usr/bin/env bash
# Play-tests a running build of KAGE and has a critic rate it, brutally.
#
#   scripts/playtest/run.sh http://localhost:8080/           # once
#   scripts/playtest/run.sh http://localhost:8080/ --watch   # after every new build
#
# The critic is the Mistral Vibe command line (`vibe`), signed in to your own
# subscription. Reading files is the only tool switched on, so it cannot change anything.
# Results go to playtests/<date-time>/, which is not committed.
set -euo pipefail

url="${1:?usage: run.sh <game url> [--watch]}"
watch="${2:-}"
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
results="$(cd "$here/../.." && pwd)/playtests"
model="${KAGE_CRITIC_MODEL:-deepseek-flash}"

review() {
  local out
  out="$results/$(date +%Y%m%d-%H%M%S)"
  node "$here/drive.mjs" "$url" "$out"
  # --max-price stops a runaway review; a normal one costs far less.
  local files
  files="$(cd "$out" && ls report.json ./*.jpg | sed 's|^\./||' | tr '\n' ' ')"
  vibe -p "$(cat "$here/critic.md")
Your only tool is read_file. The folder holds exactly these files: $files" \
    --model "$model" --workdir "$out" --trust --enabled-tools read_file --auto-approve \
    --max-turns 60 --max-price 0.50 >"$out/review.md"
  local score
  score="$(grep -Eo 'SCORE: *[0-9.]+/10' "$out/review.md" | tail -1 || true)"
  echo "$(basename "$out") ${score:-no score}" | tee -a "$results/scores.txt"
  echo "review: $out/review.md"
}

# The page names its compiled files after their contents, so it changes exactly
# when there is a new build.
build_id() {
  curl -fsS -m 20 "$url" | grep -Eo '[a-z-]+-[0-9a-f]{8,}_bg\.wasm' | head -1
}

mkdir -p "$results"
if [[ "$watch" != "--watch" ]]; then
  review
  exit
fi

last=""
while true; do
  current="$(build_id || true)"
  if [[ -n "$current" && "$current" != "$last" ]]; then
    review && last="$current"
  fi
  sleep 60
done
