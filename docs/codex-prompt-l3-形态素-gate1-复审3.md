你是对抗评审（第二路）。不放水。这是 L3 候选 2 形态素 gate1 的**第三次复审**（上轮你发现致命 bug：成熟判据缺 `.abs()`，range 下降也算「稳定」，tick≈30000 就误判成熟，从没验证非线性饱和）。我已修复。请复审。末行 `VERDICT=PASS/FAIL`。

# 修复内容

`run_turing_until_mature`（`crates/cellflesh-harness/src/lib.rs`）成熟判据：
```rust
// 修复前（bug）：range 下降也算稳定
(r - prev_range) / prev_range < 0.01
// 修复后：|变化| < 1%
(r - prev_range).abs() / prev_range < 0.01
```

另：20 seed 改用 `par_map(default_threads())` 并行（embarrassingly parallel），因为修复后单 seed 需 ~2e6 tick 真实饱和、串行太慢。

# 修复后结果（N=64/dt=1e-6/dx=1/64 冻结值，260 秒）

- `形态素_gate1_完整杀线_图灵斑图`：**PASS**。N=20 seed 并行，每个 seed 真实跑到非线性饱和（~2e6 tick，range≈0.79 量级）后才判 mature；20/20 全 mature + 5σ 显著 + 峰 m=1（k=2π）+ Moran R=10000 超 99 分位。
- `形态素_gate1_关闭自催化_峰塌缩`：**PASS**。关闭自催化（f=a−u）→ 峰功率塌缩（回到浮点噪声量级，比值远 < 0.01）。

# 请复审

1. `.abs()` 修复是否真正解决了「停时成熟假阳性」+「超预算 FAIL 死路径」两条？
2. 现在测试是否真验证了「非线性饱和 Turing 斑图」（而非线性增长期）？
3. 能否给 PASS？

VERDICT=
