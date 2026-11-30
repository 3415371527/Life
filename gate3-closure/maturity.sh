#!/bin/bash
BIN="/d/game/game/Life/target/release/cellflesh_gate3.exe"
OUT="/d/game/game/Life/gate3-closure"
for g in 100 150 200 300 400 500; do
  for ps in 2000000 8000000; do
    "$BIN" --landscape --gamma $g --d 10 --seeds 2 --pattern-steps $ps > "$OUT/mat_g${g}_p${ps}.log" 2>&1 &
  done
done
wait
echo "MATURITY DONE"
