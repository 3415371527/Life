# ③ Stage 0e 预注册：存活身体 + ego 位置 + 可见性/对比度门（仪器修复 + 正式；v1.2）

> v1.1 被 codex FAIL 的唯一承重（L3′）：**C1 双重角色自相矛盾**——§3 把 C1 放进作废门，§5 却保留“C1 不过”的正式结论格。v1.2 修：**C1 降为诊断因子**（不作废门、退出 Holm）；0e-I 仪器门只由克隆（基本+第二层+准确率+rollout）决定；§5 矩阵 C1×C2 四格全部可达。另钉：12×12 窗偏移 ±{-6..5}、对跖 +(32,32)、test 漂移、第二层门前置 oracle train 均值>0、rollout 用 test、正式 Holm 家庭 {K1,K2,K3}、ε 的 m 取 train max。官方 0d 12-seed 不改；不调 0d。

## 0. 判据：什么算“仪器修复”（四条同时满足）

a) 目标侧生态零改动（forager 经济/成本/斑块/cue/冻结参数不变）；b) 不向观测注入目标量（斑块 y 不能直接可见）；c) 修复参数只能由**仪器自身指标**（覆盖+对比度）在 train seeds 上定标并冻结，**任何克隆/C2 分数不得参与选参**；d) 统计臂/门限/判据不因修复而放宽。

## 1. baseline 仪器定标（L1+L2）

- **网格**：baseline ∈ {0.5, 1.0, 1.5, 2.0, 3.0}（每格常量，加到组织输入）；forager 收益仍只来自斑块盘。
- **K0 双判据**（沿 train 601–612 的 oracle rollout，池化）：
  1. **覆盖**：目标窗 12×12 alive 比例均值 ≥ **0.20**；
  2. **对比度**：目标窗 12×12 的 P1+P2 均值 / **对跖窗**（+32,32 偏移）12×12 的 P1+P2 均值 ≥ **2.0**；
  3. alive 总数 **train 内**半程漂移 <15%（选点只用 train；test 漂移见 §1 泛化门）。
- **窗口偏移（钉死）**：12×12 = 中心 ±{−6..=5}（偶数窗）；目标中心=活跃斑块中心或 cue 的下一斑块；对跖窗=目标中心 +(32,32)（torus wrap）；全部 wrap。
- **选点规则**：按 baseline 升序取**第一个**同时满足三项的格；**只用 train 601–612 的 oracle rollout 计算**，不碰克隆/C2 分数；选中后**冻结**，正式跑不再改。
- 全网格不过 ⇒ **Stage 0e 作废**（身体通道仍盲或场被冲平；不跑正式）。
- 若选中格在 test 501–512 的覆盖 <0.20、对比度 <2.0 或**漂移 ≥15%** ⇒ **Stage 0e 作废**（K0 泛化失败）。

## 2. 观测（58→60）与实现口径

- 60 维：coarse P1 16、coarse P2 16、local P1 9、local P2 9、E/E0、alive **12×12/144**、上一动作 5、cue_x、**ego_x/64、ego_y/64**。
- **口径钉死**：0e harness 用 **12×12 alive 窗**与 **E/E0**（0d 代码 13×13/原 E 是官方实现；0e 是新 harness，按预注册修正）。
- cue 仍 x-only；ego 是自身位姿，**不泄漏斑块 y**（y 仍只能从 P 场读出）。
- 世界其余（T/L/r/σ/c_move/c_cap/E0/时序/RNG/基板 truth table）沿用 0d v1.1；唯一世界改动=baseline。

## 3. Stage 0e-I：仪器正对照（必须先过；否则不跑正式）

- **C1（新 D1 等价物，诊断因子）**：512 维 P 场 ridge→oracle 动作；train 601–612；test 501–512；C1 vs Greedy，mean>0.0847 且 signflip_p 报告。**C1 不作废门、不进 0e-I Holm**；旧 0d D1 数值退役（世界已变）；任何决策只用 0e C1。
- **oracle 克隆**：60 维、C2 同拓扑 60→8 tanh→8→8→5、三偏置、**605 实值**；BPTT lr0.01/epoch50/trunc50/restart3；train oracle rollout。
- **仪器门（全部满足才算 Stage 0e-I 过；仅由克隆决定）**：
  1. 基本门：clone test > R=per-seed max(NoAction,CueAR1) + ε₂（ε₂=max(0.10|mean R|,0.05)），signflip_p<0.0125；
  2. **第二层门（绝对高度）**：**前置 oracle train 均值 >0**；clone test 均值 ≥ **0.8×oracle train 均值**；
  3. 训练准确率 ≥0.80 且 **test rollout ≥NoAction**；
  4. **C1 仅诊断报告**，不作废门；正式 Holm 见 §6。
- 不过 ⇒ **Stage 0e 作废**（仪器仍不可学/高度不够；不跑正式）。

## 4. Stage 0e-II：正式（0e-I 过后）

- C2：60→8 tanh、8→8、8→5；584+21=**605 符号**=1210 bit=151.25B；容器 160B；2-bit 码/突变/进化超参（pop16/20/elite2/tournament3/3×300）同 0d。
- body-ablated C2：同 60 维（含 ego）/同 cue_x，组织输入只 `baseline+patch`（无 cue_field）；Step1 max 含它；身体归因=C2 vs ablated。
- 9 臂 max：CueAR1(x-only)、Greedy、NoAction、Random、body-ablated C2、Linear-ablated、Rewired-ablated、StatField-ablated、Shuffle-ablated。
- 统计：train 601–612（best-control 选出）；test 501–512；Step1 C2 vs best + ε（ε=max(0.10|m|,0.05)）+ signflip_p<0.025；Step2 S2 vs S1（仅当 Step1 过）；body attribution C2 vs ablated（K3）。

## 5. 决策矩阵（C1×C2；克隆已过 0e-I）

| C1 | C2 Step1 | 标签（只在本仪器/架构/预算） |
|---|---|---|
| 过 | 过 | 身体级 512 维信息线性可读 + C2 成功；K3 过⇒身体归因成立；K3 不过⇒PASS 不归因身体（只归因 cue+ego+2-bit 控制器） |
| 过 | 不过 | **B5 侧**：512 维可读、60 维克隆也可学（0e-I 已过），C2 不过 ⇒ 2-bit 表征/进化是瓶颈 |
| 不过 | 过 | C2 成功（K3 过⇒身体归因；不过⇒不归因）；C1 线性读出限制，不影响 C2 结论 |
| 不过 | 不过 | 512 维线性读出限制 + C2 未过；0e-I 克隆已过 ⇒ **B5 侧**（2-bit/进化/60→C2 通道）；**不输出 B4** |

- **Stage 0e 永不输出 B4**：0e-I 要求克隆过；B4 侧（身体无可读 y）需要另一个仪器/实验，本实验不裁。
- **K1 过 ∧ K3 不过**：标签「formal PASS，但 PASS 不归因身体；只归因 cue+ego+控制器」。B12/B1（Step2）照常；身体归因单独陈述。
- **K2（Step2）**：仅当 K1 过才判；p<0.025。

## 6. 杀线（冻结）

- **K0**：baseline 网格选点通过（覆盖/对比度/漂移）；test 泛化通过（含漂移）；0e-I 仪器门（clone 基本+第二层+准确率+test rollout；**C1 仅诊断**）；不过 ⇒ 作废。
- **K1**：C2/S2 test > 9 臂 max + ε（ε=max(0.10|m|,0.05)，**m=train best-control 均值**）且 signflip_p 过 Holm；不过 ⇒ 按 §5 矩阵（C1 诊断分流），不写 B4。
- **K2**：Step2 S2 vs S1 signflip_p 过 Holm（仅 K1 过；p 按 §6 Holm 排序阈值取位；B12=K1∧K2、B1=K1∧¬K2，0d v1.0 定义）。
- **K3**：C2 > body-ablated + ε 且 signflip_p 过 Holm；不过 ⇒ PASS 不归因身体。
- **正式家庭 {K1,K2,K3}**：Holm family-wise α=0.025；排序后 p 分别 <0.00833、<0.0125、<0.025。
- **K4**：baseline 选点/冻结后不改；不调 0d；不新增种子。

## 7. 诚实先验

- codex 蒙特卡洛：base=0.5 只到覆盖 1.4%；base=1.5 覆盖 ~0.29；base=2.0 对比度塌到 1.6。因此**很可能选中 1.5**；若对比度门 2.0 在 1.5 也过不了，全网格作废，Stage 0e 不跑（诚实）。
- 克隆过 ≠ C2 过；C2 不过时按 C1 分流到 B5，不写 B4。
- K3 不过 ⇒ formal PASS 不归因身体；这是有效负结果。
- 不写「身体无用/组织无信息/身体不能补 y」。

## 8. 待 codex 裁决

1. baseline 定标（网格/覆盖/对比度/最小通过/train-only/冻结）是否堵住“为过而调”？对比度 2.0 是否合理？
2. 60 维/12×12/E-E0/605 符号/160B 是否钉死？ego 无泄漏？
3. 0e-I 仪器门（clone 基本+第二层+准确率+test rollout）是否足以判“仪器可学”？**C1 降为诊断因子**后，不作废门、不进 0e-I Holm，是否已消除双重角色矛盾？
4. §5 矩阵（C1×C2 四格全部可达）+ “永不输出 B4” + K1∧K3 标签 + 正式 Holm 家庭 {K1,K2,K3} 是否闭合？
5. 还有承重阻塞吗？若 PASS，第一条实现做什么；若 FAIL，只列承重阻塞。
