#!/usr/bin/env bash
# v5 探索性上下文（不承重、不计 FWER）：低幅 / uniform / decouple / ESN / cap off
set -euo pipefail
cd "D:/game/game/Life"
export PATH="/d/AiMiss/cache/cargo/bin:$PATH"
export HTTP_PROXY="" HTTPS_PROXY="" ALL_PROXY="" NO_PROXY="*" http_proxy="" https_proxy="" all_proxy=""
mkdir -p eval/nl-results
BIN=./target/release/metabolic_capacity_nl
SEEDS="301 302 303"

for s in $SEEDS; do
  echo "=== explore A1 amp1 seed $s ==="
  $BIN --mode pulse --base 0.5 --amp 1 --p 0.1 --seed $s \
    | tee eval/nl-results/explore-A1-$s.log
done
for s in $SEEDS; do
  echo "=== explore A4 uniform seed $s ==="
  $BIN --mode uniform --seed $s \
    | tee eval/nl-results/explore-A4-$s.log
done
for s in $SEEDS; do
  echo "=== explore A2 decouple seed $s ==="
  $BIN --mode pulse --base 0.5 --amp 5 --p 0.1 --seed $s --decouple \
    | tee eval/nl-results/explore-decouple-$s.log
done
for s in $SEEDS; do
  echo "=== explore A2 ESN seed $s ==="
  $BIN --mode pulse --base 0.5 --amp 5 --p 0.1 --seed $s --esn \
    | tee eval/nl-results/explore-esn-$s.log
done
for s in $SEEDS; do
  echo "=== explore A5 cap off seed $s ==="
  $BIN --mode pulse --base 0.5 --amp 5 --p 0.1 --seed $s --nocap \
    | tee eval/nl-results/explore-nocap-$s.log
done
echo "=== exploration done ==="
