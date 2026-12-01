# ③ Stage 0f 预注册：warm-up 稳态段（仪器修复；阈值不动；v1.0）

> 承接 Stage 0e K0 VOID（`docs/cellflesh-③-Stage0e-K0-void-findings.md`）：无 baseline 同时过覆盖/对比度/漂移。1.5 覆盖 0.228、对比 11.59（信息在），但漂移 0.915（300 tick 内组织仍在长，测量窗混入生长瞬态）；2.0/3.0 漂移小但对比度塌（1.27/1.10）。
> **Stage 0f 只加 warm-up：测量前先让组织到稳态；覆盖≥0.20、对比度≥2.0、漂移<0.15 三个阈值原样不动；不改 Stage 0e 的 K0 阈值/判据，不调 0d。**

## 0. 核心改动（唯一）

- 每个 episode = **warm-up W tick + 测量 M=300 tick**；总长 W+M。
- **warm-up [0,W)**：组织按 `F_tissue = baseline + patch_field + cue_field` 跑；forager 不参与/不计分；patch/cue 按同一 schedule 继续（T_k=50+100k，覆盖 warm-up 与测量）。
- **warm-up 不计入**覆盖/对比度/漂移；所有 K0/仪器/正式指标只取 **[W, W+M) 测量窗**。
- **测量起点 W**：forager 重置（pos=(32,32)、E0=1、上一动作=停、C2 隐态=0）；组织状态**从 warm-up 延续**（身体已稳态）；测量窗的 patch/cue 用 schedule 在 [W,W+M) 的部分。

## 1. warm-up 长度定标（tissue-only，不用克隆/C2）

- **W 网格**：{0,50,100,150,200,300}。
- **稳态判据**（只跑组织，输入 baseline+patch+cue，**无 forager/无克隆/C2**）：
  - 在 train 601–612 的每个 seed 上，记录 alive 总数；
  - 对候选 W，要求相邻两个 50-tick 窗的相对变化都 <5%：
    `|alive(W+50)-alive(W)|/alive(W) < 0.05` 且 `|alive(W+100)-alive(W+50)|/alive(W+50) < 0.05`（alive 取窗口均值；torus 无关）。
- **选点**：每个 baseline 独立按 W 升序取**第一个**满足稳态判据的 W（baseline 网格同 0e：{0.5,1,1.5,2,3}）；若某 baseline 无 W 满足 ⇒ 该 baseline 不可用。
- **约束**：W 只用组织指标（alive 稳态），**不得使用 K0 覆盖/对比度通过与否、克隆/C2 分数**。
- 全部 baseline 都无 W ⇒ **Stage 0f 作废**（组织在该输入族内无法稳态；不跑正式）。

## 2. K0（阈值原样）

- 对每个可用 baseline（其 W 已定标冻结），在 **测量窗 [W,W+M)** 上：
  1. **覆盖**：目标 12×12 窗 alive 比例均值 ≥ **0.20**（同 0e）；
  2. **对比度**：目标窗 P1+P2 均值 / 对跖(+32,32) 窗 P1+P2 均值 ≥ **2.0**（同 0e）；
  3. **漂移**：**测量窗内**前半/后半 alive 总数相对差 < **0.15**（同 0e；不再用含瞬态的全程）。
- **基线选点**：baseline 升序取第一个同时过三项的；冻结 baseline+W；test 501–512 用同一 W/基线跑泛化门（覆盖/对比度/漂移同阈值）；不过 ⇒ 作废。
- **阈值 0.20/2.0/0.15 不改**；W 是通过稳态判据定的，不是为了让 K0 过。

## 3. 观测/0f-I/0f-II（沿用 0e，只把测量窗改为 [W,W+M)）

- 观测 60 维：coarse P1 16、coarse P2 16、local P1 9、local P2 9、E/E0、alive 12×12/144、上一动作 5、cue_x、ego_x/64、ego_y/64；ego 不泄漏斑块 y；cue 仍 x-only。
- **0f-I 仪器**（必须先过）：C1（512 维 P ridge→oracle 动作，诊断因子）+ oracle 克隆（60 维、C2 同拓扑 60→8→8→5、三偏置、605 实值、BPTT lr0.01/epoch50/trunc50/restart3）；克隆门=基本门（>R+ε₂，signflip_p<0.0125）+ 第二层门（clone test≥0.8×oracle train，前置 oracle train>0）+ 准确率≥0.80 + test rollout≥NoAction；不过 ⇒ 作废，不跑正式。
- **0f-II 正式**：C2 60→8→8→5（605 符号/160B）、body-ablated C2、9 臂 max、train 601–612/test 501–512、Step1/Step2/body attribution、B12/B1/B5/B4、正式 Holm {K1,K2,K3} —— 全部沿用 0e v1.2；**测量窗 = [W,W+M)**。
- C1 仍为诊断因子（不作废门、不进 0e-I Holm）；Stage 0f 永不输出 B4。

## 4. 杀线（冻结）

- **K0a（warm-up 定标）**：W 由 tissue-only 稳态判据（相邻两 50-tick 窗 alive 变化<5%）在 train 上定标；不得用 K0/克隆/C2；全 baseline 无 W ⇒ 作废。
- **K0b（测量窗）**：覆盖≥0.20、对比度≥2.0、测量窗内漂移<0.15；baseline 升序第一；test 泛化；不过 ⇒ 作废。
- **K0c（仪器）**：0f-I 克隆门全过；不过 ⇒ 作废。
- **K1/K2/K3**：同 0e v1.2（C2>9 臂 max+ε 且 signflip Holm；Step2 仅 K1 过；K3 身体归因；正式 Holm {K1,K2,K3}）。
- **K4**：baseline/W 冻结后不改；不调 0d/0e 阈值；不新增种子。

## 5. 诚实先验

- 1.5 的覆盖/对比已很好；W 可能只需 100–200 tick 让 alive 到稳态；若 1.5 在 W=200 后漂移<0.15，则 K0 可能在 1.5 过，Stage 0f 可进 0f-I。
- 2.0/3.0 对比度塌是饱和问题，warm-up 救不了；预计仍不过。
- warm-up 只解决稳态，不保证克隆/C2 可学；0f-I 仍可能作废（仪器层不可学）——那是有效结果，不改阈值、不调任务。
- 不写「身体无用/组织无信息/身体不能补 y」。

## 6. 待 codex 裁决

1. warm-up 设计（W+M、测量窗 [W,W+M)、forager 重置、组织延续）是否唯一可执行？patch/cue schedule 在 warm-up 与测量之间是否连续/无泄漏？
2. W 定标（tissue-only 稳态判据、相邻两 50-tick 窗<5%、baseline 独立、W 升序第一）是否堵住“用 K0/克隆调 W”？5% 是否合理？
3. K0 阈值原样（0.20/2.0/0.15）在测量窗上是否成立？baseline 升序第一 + test 泛化是否够？
4. 0f-I/0f-II 沿用 0e v1.2 是否有未携带的修正？C1/克隆/矩阵/Holm 是否仍闭合？
5. 还有承重阻塞吗？若 PASS，第一条实现做什么；若 FAIL，只列承重阻塞。
