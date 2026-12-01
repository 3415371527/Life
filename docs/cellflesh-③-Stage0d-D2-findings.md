# ③ Stage 0d 正对照诊断 D2：oracle 克隆结果

> 预注册：`docs/PREREGISTRATION-③-Stage0d-正对照诊断.md`（v1.3，codex PASS）。
> 实现：`src/bin/metabolic_info_stage0d_d2.rs`；日志 `eval/nl-results/stage0d-d2.log`。
> **不改官方 12-seed 结果；不调 Stage 0d。**

## 设计（预注册 §3）

- 架构：C2 同拓扑 58→8 tanh、8→8 递推、8→5、三偏置 b1+b2+b3、589 实值；BPTT lr=0.01、epoch=50、trunc=50、restart=3；按 train 净能量选 restart。
- 训练：train 601–612 的 oracle/greedy rollout（obs58 + 动作标签）。
- 主轴 = oracle 克隆；greedy 克隆仅报告。
- 基本门：clone > R=per-seed max(NoAction,CueAR1) + ε₂，且 `signflip_p<0.0125`（Holm family {D1,D2-oracle}；D1 p=1.0）。
- 第二层门：clone test 均值 ≥ 0.8×oracle train 均值 = 2.2421。

## 结果

- oracle train 均值 = **2.8026**；**组织可见性覆盖 = 0.0106**（斑块附近 12×12 窗的 alive 比例，仅 ~1%）。
- **oracle 克隆**：test 均值 = **−0.9031**；R（per-seed max(NoAction,CueAR1)）均值对应 d：mean = **−1.2998**，ε₂=0.05，`signflip_p` = **1.0000**；**基本门 false、第二层门 false**。
- **greedy 克隆**：test 均值 = **−0.1792**（仅报告，同样差）。
- **oracle 克隆 train 动作准确率 = 0.9319**（能拟合 oracle 轨迹上的标签，但 rollout 失败）。
- D1 p=1.0；Holm 家庭 {D1,D2-oracle}；D2 p<0.0125 不成立。

## 判决（6 宫格）

**C1 不过 × oracle 克隆未过基本门 ⇒「本任务/观测在仪器层不可学；B4/B5 未决，不写 B4」。**

- 这不是「身体没有 y」的证据，也不是「身体有用」的证据。
- 关键诊断：
  1. **93% 标签准确率 vs rollout −0.90**：克隆在 oracle 轨迹上能拟合标签，但自己 rollout 时分布漂移——典型的 **POMDP 自定位**问题（obs58 无 ego 位置；8 隐单元纯递推做里程计）。
  2. **组织可见性仅 1.06%**：斑块附近组织几乎为空，obs58 的 P 通道对斑块信号近乎盲；克隆天花板远低于 100%。
  3. greedy 克隆也差（−0.18），说明不是 oracle 标签特有的问题。
- D3（量化/warm-start）**按预注册条件跳过**（第二层门未过）；D4 仅报告，暂不跑。

## 下一步（不调 Stage 0d）

- 诊断结论：**当前观测/任务在仪器层不可学**；先开 **Stage 0e 新预注册**，把：
  - **ego 位置/局部梯度可观测性**写进观测（解决 POMDP 自定位）；
  - **组织可见性**（斑块附近 alive 比例）作为设计门槛/协变量，避免「身体通道近乎盲」；
  - 控制器/预算/架构按新预注册升级。
- **不回头调 Stage 0d 的 cue/网格/冻结点**；不写「身体无用/组织无信息」。
