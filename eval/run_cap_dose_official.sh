#!/usr/bin/env bash
# v5 主实验：cap 1.5 vs 2.0 配对（两臂同进程、共享 PCA/标准化/残余化、配对 null）
set -euo pipefail
cd "D:/game/game/Life"
export PATH="/d/AiMiss/cache/cargo/bin:$PATH"
export HTTP_PROXY="" HTTPS_PROXY="" ALL_PROXY="" NO_PROXY="*" http_proxy="" https_proxy="" all_proxy="" http_proxy="" https_proxy="" all_proxy=""
mkdir -p eval/nl-results

BIN=./target/release/metabolic_cap_dose

echo "=== pilot seed 7 (calibration only, excluded from official) ==="
$BIN --seed 7 --amp 5 --base 0.5 --p 0.1 --cap-ref 2.0 --cap-test 1.5 \
  | tee eval/nl-results/capdose-pilot-seed7.log

echo "=== self-pair K0 (cap2 vs cap2, should be Delta=0) ==="
for s in 201 202; do
  $BIN --seed $s --amp 5 --base 0.5 --p 0.1 --cap-ref 2.0 --cap-test 2.0 \
    | tee eval/nl-results/capdose-selfpair-$s.log
done

echo "=== official seeds 101-108 ==="
for s in 101 102 103 104 105 106 107 108; do
  $BIN --seed $s --amp 5 --base 0.5 --p 0.1 --cap-ref 2.0 --cap-test 1.5 \
    | tee eval/nl-results/capdose-$s.log
done

echo "=== aggregate ==="
# 只聚合正式 seeds（显式排除 pilot/self-pair；awk 内也对 seed 7 做二次保险）
awk -f eval/aggregate_cap_dose.awk eval/nl-results/capdose-10[1-8].log eval/nl-results/capdose-selfpair-*.log \
  | tee eval/nl-results/capdose-summary.txt
