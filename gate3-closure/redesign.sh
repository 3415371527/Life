#!/bin/bash
BIN="/d/game/game/Life/target/release/cellflesh_gate3.exe"
OUT="/d/game/game/Life/gate3-closure"
# 单符号播种 spec 扫（γ=500, 20 held-out seed）—— per-capita rspec 口径
for spec in 0.1 0.15 0.18 0.2 0.25 0.3; do
  "$BIN" --formal --single --gamma 500 --d 10 --spec $spec --seeds 20 --seed-offset 200 --ticks 2000 --invasion-steps 100 --nperm 10000 > "$OUT/single_spec${spec}.log" 2>&1 &
done
# γ=100 用 8e6 pattern 重跑入侵（codex：2e6 欠成熟）
"$BIN" --formal --gamma 100 --d 10 --spec 0.3 --seeds 20 --seed-offset 200 --ticks 2000 --invasion-steps 100 --nperm 10000 --pattern-steps 8000000 > "$OUT/gamma100_8e6.log" 2>&1 &
wait
echo "REDESIGN DONE"
