# PREREGISTRATION — 受控入侵/固定实验（「自然取代」的重构，v1 冻结前待 codex 审）

> 背景：细胞汤的「自然取代」被 codex 二审判死 —— 无有益突变轴（threshold=1.0 已是全局最优）+ `s_mutant` 事后算。
> 本实验把 **fitness 改成输入变量**，测「更适入侵者能否竞争性取代 resident」，并与中性漂变基线分离。
> 这是「竞争性取代」唯一能立住的口径。规格冻结前先送 codex 审杀线。

## 1. 目标

测**固定概率 P_fix(Δs)**：一个已知 fitness 优势 Δs 的入侵者，1 格低频入侵已饱和的 resident，能否固定（占满全群、resident 灭绝）。
与中性对照 P_fix(0)=1/N 分离，证明**选择（非漂变）**驱动取代。

## 2. 架构与机制（复用完 harness，不改 substrate）

- **两类型**：resident 阈值 T_r、invader 阈值 T_i。fitness ∝ 1/threshold（能量效率）。
- **μ=0**（竞争阶段无突变，类型保持纯净）。血统用**祖先 lineage**（harness 侧 `Grid.lineage`，非基因组），
  中性对照（T_i=T_r 同基因组）也能追踪「入侵谱系」。
- 无 keep/eliminate，死活纯守恒物理结算；选择是涌现的（低阈值者能量效率高、复制更多）。

## 3. 冻结参数

- 网格 64×64 torus；`D=1.0`、`μ=0`、`r_inject=10.0`、`r_decay=0.001`（能量充足，两类型都能存活并竞争）。
- 饱和相：1 格 resident 于近源 (1,1)，跑 `T_sat=5000` tick 到平衡。
- 入侵相：饱和后放 1 格 invader（随机空格），跑 `T_comp=20000` tick。
- 结局：Fixated（invader lineage = 全部活格、resident lineage=0）/ Extinct（invader lineage=0）/ Coexist（两者>0）。
- `n_seeds=500`/臂；臂 = T_i ∈ {5.0（中性）, 3.0, 1.0}，T_r 固定 5.0。

## 4. kill-line（四审后最终版）

- **K-I1 中性漂变基线**：T_i=T_r（Δs=0）→ `1/N` 落在中性 P_fix(0) 的 Wilson 95% CI 内（客观二项检验，
  H0：中性固定概率=1/N）。若 1/N 在 CI 外 → 模型中性动力学有系统性偏差。
- **K-I2 选择放大**：T_i<T_r（fitter）→ 双比例 z 检验 vs 中性 p<0.05 **且** P_fix 下界 ≥ 0.2。
- **K-I3 剂量响应**：三个 T_i 水平 → P_fix 下界单调递增。
- ~~K-I4 Moran 定量~~ 已砍（空间 birth-death ≠ Moran 公式，伪定量，见 §6）。

## 5. 死=换机制不换目标

- K-I2 若 FAIL（有益入侵者不固定）→ 选择机制没接上（能量效率没转成复制优势）→ 查 harness 物理。
- K-I1 若 FAIL（1/N 不在中性 CI 内）→ 空间结构/中性动力学有系统性偏差 → 查网格/注入几何。
- 全 PASS = 「竞争性取代」由**输入 Δs** 驱动、与漂变分离，才可把「自然取代」写回规格。

## 6. 实现偏差（codex 三审点名，全披露）

初版 prereg 到最终实现之间的偏差，逐条记录（不再是「静默替换」）：

| 预注册 | 实现 | 原因 |
|---|---|---|
| n_seeds=500 | 300 | 算力；P_fix 效应量足够大，300 种子 CI 已可区分 |
| T_comp=20000 | 15000 | 有益臂固定极快（~几千 tick），15000 足够 |
| D=1.0 | 0.5 | D=1.0(keep=0) 付不起代谢成本、无法建群（迭代 2/5） |
| 4 角注入 | 均匀注入 INJECT_UNIFORM=0.02 | 4 角注入造空间梯度、宜居区=近源一小片（迭代 4） |
| invader「随机空格」 | 「随机 resident 细胞突变产生」（继承能量/位置） | 三审 confound：500 能量 founder 给中性 3.2× 起始优势 |
| K-I4「校准复制率 r，s=(r_i−r_r)/r_r」 | Kimura s=T_r/T_i−1 + 砍掉 Moran K-I4 | r 校准在平衡时≈0 爆掉；Moran 对空间 birth-death 不适用（三审） |
| K-I4 Moran 定量 | K-I1 改「1/N ∈ 中性 Wilson 95% CI」 | 伪定量，换成客观二项漂变基线 |

**代谢机制是预注册后新增**（原 prereg 无代谢）：代谢成本=threshold×0.05（R* 竞争的 fitness 轴）。
这是 codex 二审 §③「固定代谢成本」处方的落实，属「换机制不换目标」。

