#!/bin/bash
BIN="/d/game/game/Life/target/release/cellflesh_gate3.exe"
OUT="/d/game/game/Life/gate3-closure"

# A) spec sweep (γ=500, 20 held-out seeds, effect ∝ u_opt 经验支撑)
for spec in 0 0.05 0.1 0.2 0.3; do
  "$BIN" --formal --gamma 500 --d 10 --spec $spec --seeds 20 --seed-offset 200 --ticks 2000 --invasion-steps 100 --nperm 10000 > "$OUT/spec${spec}.log" 2>&1 &
done

# B) maturity 3rd time point (32e6, 2 seed)
for g in 100 150 200 300 400 500; do
  "$BIN" --landscape --gamma $g --d 10 --seeds 2 --pattern-steps 32000000 > "$OUT/mat_g${g}_p32000000.log" 2>&1 &
done

wait
echo "SPEC_MATURITY DONE"
