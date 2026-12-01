你是对抗评审（第二路）。不放水。逐条结论，末行 `VERDICT=PASS/FAIL`。

这是 v5.1：只修你 v5 FAIL 列出的「冻结文档与自身纪律不一致」四项，设计本体未变（你说已合格）。请只审这些修改是否到位，无需重设计。

## K1（MDE 绑定检验口径）已改
- 主检验绑定 = 逐 seed Δ_debias(sp10) 的精确符号翻转（2⁸=256）；单侧全正 p=0.0039，7/8 正 p=0.035；**拒绝域 p<0.05 即 ≥7/8 正**。
- MDE 按绑定检验写：d≈1 时功效约 63%，d≈0.6 约 31%；单侧配对 t 的 80%/42% 只作参照、不绑定。
- 判定行改为「p<0.05（≥7/8 正）且 mean>0」，删除 ≥6/8。

## K2（S1/S2 矛盾）已改
- S1 **只用 p_tot**（P1_total/P2_total，2 维）；明写「由 u=min(r,cap) 定义性决定，无独立信息量，只作描述，不得佐证 H_cap」。
- `summary3`（含 alive）跨 cap **禁止解释**，只打印数值。
- 专用 binary 输出标签已从 `summary` 改为 `summary3`，代码与预注册同步。

## K3（账目）已改
- §7 探索清单补齐 A5 cap off 3 seeds；探索共 5 组 ×3 seeds（A1 amp1 / A4 uniform / A2 decouple / A2 ESN / A5 cap off）。

## K4（runner + 聚合器 + pilot 日志）已落地
- `eval/run_cap_dose_official.sh`：pilot seed7 + self-pair seeds 201–202 + official 101–108 + 聚合。
- `eval/aggregate_cap_dose.awk`：解析 KEY/DIAG/PCA；精确符号翻转 256 配置；K0 门（sat 差≥0.10、漂移<15%、conv_res≤0.05、taps≤0.005 且 Δ=0、lr Δ=0 且 QMC≤max(shift,0.01)、self-pair |Δ|≤0.005）；同尺度比值；S1 p_tot 描述；AUX 两臂各自 vs shift99 纯报告。
- pilot 原始日志已入库：`eval/nl-results/capdose-pilot-seed7.log`；self-pair 已验证 Δ_debias=0（`capdose-selfpair-201.log`）。

## 非承重必写项已并入预注册
- r 分位逐臂报告（DIAG：r_mean/r_max/r_p50/r_p90/r_p99；pilot cap2 r_p90=0.00 vs cap1.5 r_p90=2.00，r_mean 0.03 vs 0.41），并写明备选解释「收紧 cap 改变 r 储存/工作点 regime」。
- self-pair 入 K0（cap_ref=cap_test=2，seeds 201–202，|Δ_debias(sp10)|≤0.005）。
- λ 扫描与 P 场漂移仅报告。
- Q8 口径模板将前置冻结进 findings（支持/不支持/仅 p_tot 支持/两臂不过 shift99 四档 + 禁词全表）。
- 「两臂世界 RNG seed 相同但动力学不同 → 随机流发散」表述已写死，禁称「同噪声实现」。

## 请审
1. 上述 K1–K4 是否逐条到位？MDE 的 63%/31% 与你要求一致吗？
2. S1/S2 的拆分是否彻底（p_tot 描述、summary3 禁解释）？
3. 聚合器的判定逻辑（p<0.05 且 mean>0 且 ≥7/8）与 K0 门是否与预注册一致？self-pair 容差 0.005 是否合理？
4. 还有哪些文档/代码不一致会导致冻结失效？
5. 若到位，请直接 PASS；不要引入新的设计变更。

末行 VERDICT。
