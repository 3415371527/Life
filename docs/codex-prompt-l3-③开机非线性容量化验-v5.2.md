你是对抗评审（第二路）。不放水。只审 v5.2 是否修完你 v5.1 FAIL 的 K4 + Q4 项。设计本体不变。

## K4-1：pilot 混入 → 已修并实测
- runner 聚合改为显式 `capdose-10[1-8].log` + `capdose-selfpair-*.log`，不再 glob 全部。
- 聚合器内再加保险：`if (seed==7) continue`。实测：`awk ... pilot + selfpair` 输出「NOTE: excluding pilot seed 7」+「0 treatment runs, 1 self-pair runs」。
- pilot 日志已用当前代码重跑并入库 `eval/nl-results/capdose-pilot-seed7.log`。

## K4-2：p 统计量口径 → 已改为符号计数
- `pflip = Σ_{k=pos..n} C(n,k) / 2^n`（comb 函数实现）。n=8：全正 → 1/256=0.0039；7/8 正 → 9/256=0.035。
- 判定仍为 pflip<0.05 且 mean>0 且 pos≥7；与预注册一致。

## Q4 其余不一致 → 已修
1. **Q8 模板 + 禁词全表**：物化进 `docs/cellflesh-③开机非线性容量化验-findings.md` §0（模板 A–D + 全表）与预注册 §6；findings 已存在（结果段占位待填）。
2. **P 场漂移**：`metabolic_cap_dose` 的 `run_arm` 新增 p1_drift/p2_drift（train/test 均值相对差），DIAG 行输出；pilot：ref/test 均 0.004/0.004。预注册 S5 已加该条目与产物来源。
3. **λ 扫描**：`metabolic_cap_dose` 新增 `LAMBDA scan sp10`（λ=0.1/1/10，两臂 + Δ，仅报告；pilot 全为 0.0323/0.0361，Δ≈0.004）。预注册 S5 已写明来源。
4. **版本戳**：预注册标题 v5.1、状态「待 v5.1 PASS」、§7 指针 `codex-report-...-v5.1.md`；findings 标题/预注册 v5.1。
5. **self-pair max**：awk 已改为真正 max（sm 计算），门判定不变（≤0.005）；实测 self-pair Δ=0。

## 请审
1. K4-1/K4-2 是否到位？聚合器实测行为是否满足「n=8、2⁸、pilot 排除」？
2. Q4 五项（模板物化、P 漂移、λ 扫描、版本戳、self-pair max）是否到位？
3. 还有任何会让冻结失效的文档/代码不一致？
4. 若到位请直接 PASS，不要新增设计变更。

末行 VERDICT。
