# ③ Stage 0d 正对照诊断 D1：C1 全局读出结果

> 预注册：`docs/PREREGISTRATION-③-Stage0d-正对照诊断.md`（v1.3，codex PASS）。
> 实现：`src/bin/metabolic_info_stage0d_diag.rs`；日志 `eval/nl-results/stage0d-d1.log`。
> **不改官方 12-seed 结果；不调 Stage 0d。**

## 设计（预注册 §2）

- 特征：512 维 P 场（16×16×2，full body），tick 前组织态；train 601–612 的 oracle rollout（3600 行）。
- 目标：oracle 动作 one-hot；ridge λ=1；train 标准化；argmax→动作。
- test 501–512：C1 rollout 净能量 vs Greedy 配对；通过 = mean(d)>0.0847 且官方 `signflip_p`（幅值加权 2¹² one-sided）过门（Holm 家庭 {D1,D2-oracle}）。

## 结果

| seed | C1 | Greedy |
|---|---|---|
| 501 | −0.3740 | 0.8530 |
| 502 | −0.2130 | 1.9860 |
| 503 | −0.3600 | 0.2890 |
| 504 | −0.1640 | 2.5500 |
| 505 | −0.1500 | 1.7040 |
| 506 | −0.3250 | 1.6570 |
| 507 | −0.4370 | 0.1030 |
| 508 | −0.3250 | 1.3370 |
| 509 | −0.2690 | −0.0210 |
| 510 | −0.2830 | 1.8000 |
| 511 | −0.3110 | −0.0400 |
| 512 | −0.2900 | 1.1000 |

- mean(d) = **−1.4016**；ε=0.0847；`signflip_p` = **1.0000**；mean>ε=false，p<0.025=false。
- C1 绝对值也低于 NoAction（−0.15）——线性读出同样没学会基本追踪。

## 判决（按预注册 §2 标签）

**C1 FAIL ⇒ 「不足以支持 B5（仪器侧）；B4/B5 继续未决，不自动 B4」。**

- 这只说明：512 维 P 场的**全局线性读出**（ridge→oracle 动作）在本任务/Train 上没学到追踪；**不证明**身体没有 y 信息，也不证明身体有用。
- C1 是线性仪器；非线性/有递推的 D2 克隆（58 维观测、C2 同拓扑、实值 BPTT）才是「观测/架构可学性」的判别器。
- 6 宫格当前行：C1 不过 × oracle 克隆（D2 待跑）。

## 下一步

- **D2**：oracle 克隆（C2 同拓扑 58→8→8→5、三偏置、589 实值、BPTT，lr0.01/epoch50/trunc50/restart3），train oracle/greedy rollout；基本门 vs R=per-seed max(NoAction,CueAR1)；第二层门 0.8×oracle train=2.2421；greedy 克隆仅报告。
- **D3**：仅当 oracle 克隆过第二层门；量化前置门（601–603 池化，q≥nq−20%|nq| 且 q>NoAction@601–603）；warm-start 0xA002/601–603。
- **D4**：12×12 下重进化 0xA002（非官方基因组）评估 ThresholdOff，仅报告。
- 官方 12-seed 不改；不写「身体无用/组织无信息」。
