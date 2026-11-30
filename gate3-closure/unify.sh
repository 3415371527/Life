#!/bin/bash
BIN="/d/game/game/Life/target/release/cellflesh_gate3.exe"
OUT="/d/game/game/Life/gate3-closure"
# 统一口径：全 γ 单符号 spec=0.3（γ=100 用 8e6，其余 2e6 已证收敛）
"$BIN" --formal --single --gamma 100 --d 10 --spec 0.3 --seeds 20 --seed-offset 200 --ticks 2000 --invasion-steps 100 --nperm 10000 --pattern-steps 8000000 > "$OUT/single_g100_spec03.log" 2>&1 &
"$BIN" --formal --single --gamma 150 --d 10 --spec 0.3 --seeds 20 --seed-offset 200 --ticks 2000 --invasion-steps 100 --nperm 10000 > "$OUT/single_g150_spec03.log" 2>&1 &
"$BIN" --formal --single --gamma 200 --d 10 --spec 0.3 --seeds 20 --seed-offset 200 --ticks 2000 --invasion-steps 100 --nperm 10000 > "$OUT/single_g200_spec03.log" 2>&1 &
"$BIN" --formal --single --gamma 300 --d 10 --spec 0.3 --seeds 20 --seed-offset 200 --ticks 2000 --invasion-steps 100 --nperm 10000 > "$OUT/single_g300_spec03.log" 2>&1 &
# γ=500 spec 扩展（解决 0.25→0.3 反转 + 验 floor）
"$BIN" --formal --single --gamma 500 --d 10 --spec 0.35 --seeds 20 --seed-offset 200 --ticks 2000 --invasion-steps 100 --nperm 10000 > "$OUT/single_spec0.35.log" 2>&1 &
"$BIN" --formal --single --gamma 500 --d 10 --spec 0.4 --seeds 20 --seed-offset 200 --ticks 2000 --invasion-steps 100 --nperm 10000 > "$OUT/single_spec0.4.log" 2>&1 &
"$BIN" --formal --single --gamma 500 --d 10 --spec 0.5 --seeds 20 --seed-offset 200 --ticks 2000 --invasion-steps 100 --nperm 10000 > "$OUT/single_spec0.5.log" 2>&1 &
wait
echo "UNIFY DONE"
