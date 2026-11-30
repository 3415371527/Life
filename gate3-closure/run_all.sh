#!/bin/bash
BIN="/d/game/game/Life/target/release/cellflesh_gate3.exe"
OUT="/d/game/game/Life/gate3-closure"
COMMON="--formal --d 10 --seeds 20 --seed-offset 200 --ticks 2000 --invasion-steps 100 --nperm 10000"

run() {
  local name="$1"; shift
  "$BIN" $COMMON "$@" > "$OUT/$name.log" 2>&1 &
}

# γ sweep (spec=0.3, differentiated)
run gamma100_spec03  --gamma 100 --spec 0.3
run gamma150_spec03  --gamma 150 --spec 0.3
run gamma200_spec03  --gamma 200 --spec 0.3
run gamma300_spec03  --gamma 300 --spec 0.3
run gamma400_spec03  --gamma 400 --spec 0.3
run gamma500_spec03  --gamma 500 --spec 0.3

# no-differentiation control arm (spec=0.0)
run gamma100_spec00  --gamma 100 --spec 0.0
run gamma500_spec00  --gamma 500 --spec 0.0

wait
echo "ALL DONE"
