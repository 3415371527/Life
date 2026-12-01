# ③ Stage 0b 预注册：短命斑块拦截（预测→行动→代谢闭环，v1.8）

> v1.7 被 codex FAIL 的三条承重：(a) 「非预测集」里的统计场/shuffle/随机重连按 v1.9 定义**保 cue**，会学到 cue≈oracle，oracle 门照样自毁；(b) Step 1 的 ε 锚在含 cue 的 best-control，而全网格 oracle−cue ≤0.021 < ε 地板 0.05 → 门槛恒高于 oracle 天花板，B12/B1 不可达；(c) §0/§5/§6 文本不一致。v1.8 修：**主判据 = C2 vs cue-ablated 非预测对照 max**（cue 观测置 0 + 组织输入去 cue_field）；cue-present 版本（cue-AR1/线性+cue/C2+cue）是**预测参照**，不进 max；oracle 门只对 cue-ablated max；C2 vs cue-AR1 仅报告（本任务 cue≈oracle，身体增量不可测）；pilot 第 6 条件代理非预测 max；预计首过点 (0.007,0.040)。

> 上级纲领：`docs/③-信息处理-穷尽方法研究与最高上限路线.md`（v4，codex PASS）。
> 承接：`docs/③-Stage0-pilot-void-findings.md`——Stage 0 连续移动高斯任务在 18 点 pilot 全灭（任务不可判别），按预注册 VOID；本文件是**任务重设计 = 新预注册**，不调 Stage 0 网格。
> pilot 9–13 仅校准、排除；正式 train 601–612 / test 501–512。

## 0. 主问题与决策（沿用 Stage 0 v1.9，只换任务）

**主问题**：同一闭环/世界/能量预算下，C2 在 **S2（异质时间尺度）** 上，held-out test 的净能量/生存是否 > 训练集选出的**最强非预测（cue-ablated）对照** + ε？S2 是否 > S1？
> v1.8 明确：cue-AR1 是**可学预测器**，不是非预测对照；C2 vs cue-AR1 是**次要预测参照**（本任务 cue≈oracle，余量 <0.05，身体增量在此 ε 下不可测，只报告，不作主判据）。

**决策矩阵**（互斥穷尽）：
- Step 1（评估格 = C2/S2，test）：C2 > **非预测对照 max**（cue-ablated：贪心/无行动/随机/线性-无cue/随机重连-无cue/统计场-无cue/shuffle-无cue）train 选出 + ε。
  - 否且 C1 > 非预测 max + ε（同检验）⇒ **B5 诊断格**：新 Stage 1 格（自带 S1/S2、train 621–632/test 521–532、同额预算、只跑一次；不重查 C1）。Step1 过→Step2；不过→B4。
  - 否且 C1 也不过 ⇒ **B4**：无信息处理超出对照；转 L3.2/重定义。
  - 是 ⇒ Step 2。
- Step 2：S2 在 C2 下 > S1 + ε（test 配对）；是⇒B12（锁 S2+C2），否⇒B1（锁 C2）。
- C1 仅仪器；成功按同一 ε/检验，仅 B5 诊断。

## 1. 世界（短命斑块；冻结）

- 64×64 torus；episode 300 tick。
- **斑块表**：world seed 预生成 `(T_k, p_k)`：`T_k = 50 + k·100`（k=0,1,2；T=50,150,250）；`p_k` 为整数格，均匀随机；斑块在 `[T_k, T_k+40)` 活跃；活跃时 `patch_field(x,y)=1` 当 torus 距离 `d(p_k,(x,y)) ≤ 4`（欧氏），否则 0。**不消耗**（斑块是地点，不是存量）。
- **cue**：在 `[T_k−20, T_k)` 每 tick 产出一个带噪中心 `q_t = p_k + N(0,3²)`（每轴独立）；其 cue 场 `cue_field(x,y)=exp(−d(q_t,(x,y))²/(2·3²))`；窗口外 cue 场=0。forager 的 cue 观测 = `q_t`（2 维）；窗口外=(0,0)。cue-AR1 在窗口内对 q_t 做 20 tick 滑动平均。
- **组织输入**：`F_tissue[i] = patch_field[i] + cue_field[i]`（∈[0,2]）；组织 tick 使用 `F_tissue`（与 Stage 0 的 F_t 时序相同：消耗前）。
- **边界统一**：组织扩散/复制落点/观测块/斑块中心/forager/cue 场/距离全部 torus wrap。
- **时序**：① 由斑块表/cue 算 `F_tissue_t`；② forager 用 t−1 末 P 场+E+上一动作+cue_t 选动作；③ 移动/成本/捕获（在活跃斑块盘内才捕获）/无消耗；④ 组织 tick 用 `F_tissue_t`；⑤ 记录（无移动食物场/无 D 回涨——斑块离散，无连续 D）。
- **初值**：forager (32,32)；E0=1.0；上一动作=停；RNN 隐态=0（每 episode 重置）；斑块表/cue 噪声由 world seed 预生成。

### 1.1 数值转换（冻结，逐字）

- **SplitMix64**：**构造器 `new(seed): state = seed.wrapping_add(0x9E3779B97F4A7C15)`**（与仓库旧实现一致；不是 state=seed）；每次 `next()`：`state += 0x9E3779B97F4A7C15`；`z=state`；`z=(z^(z>>30))*0xBF58476D1CE4E5B9`；`z=(z^(z>>27))*0x94D049BB133111EB`；`z^=z>>31`；`next() = (z>>11) as f64 / (1u64<<53) as f64 ∈[0,1)`。rngP/rngC/rngR 三流构造均按此执行。
- **斑块位置**：k=0..2，`px = ((rngP.next()*64.0) as usize) % 64`，`py = ((rngP.next()*64.0) as usize) % 64`（**先 px 后 py**；rngP=SplitMix64(ep_seed^0xF00D)）。
- **cue 噪声**：窗口内每 tick、每轴：`u1=max(rngC.next(),1e-12)`，`u2=rngC.next()`，`z=(-2 ln u1).sqrt()*cos(2π u2)`，`q_axis=p_axis+3.0*z`（**先 x 后 y；每轴两次 next**；rngC=SplitMix64(ep_seed^0xBEEF)）。
- **随机动作**：`u=rngR.next()`；`a=((5.0*u) as usize).min(4)`（rngR=SplitMix64(ep_seed^0x5EED)）。

## 2. Forager/能量

- 位置整数 (x,y)；动作 {上,下,左,右,停}；移动 1 格（torus）；移动成本 c_move，维持 c_maint=0.0005/tick；捕获：若当前位置在**活跃斑块**盘内（d≤4），`gain=c_cap`（每 tick 固定，不衰减）；E≤0→episode 结束。
- **主指标 = 每 episode 平均净能量**（Σgain−Σmove−Σmaint，无上限）；次 = 生存时间（≤300）。

## 3. 观测（59 维；所有控制器共用）

- 全局粗 P1/P2：组织 16×16 空间场再 4×4 块平均 → 4×4 每场 =16，共 32；
- 局部 3×3 P1/P2：forager 所在 4×4 块周围的 3×3 块（torus）→ 9×2=18；
- E/E0（1）；12×12 窗 alive/144（1）；上一动作 one-hot（5）；cue（2）。
- 合计 32+18+1+1+5+2=**59 维**。

## 4. 控制器/基因组（对等性）

- **C2**：59→8 tanh，递推 8→8，8→5 logits/argmax；权重 59·8+8·8+8·5=472+64+40=576；偏置 8+8+5=21；共 **597 个 2-bit 符号** = 1194 bit = 149.25 字节；**基因组 160 字节**（前 597 符号用，其余 neutral）。
- **同维线性**：59→5 权重 295+偏置 5=**300 符号**=600 bit=75 字节；同一 160 字节容器（前 300 用，其余 neutral）；同 init/突变/调度；无递推。
- 2-bit 码 {−1.5,−0.5,0.5,1.5}；小端 4 符号/字节；符号序 层1→层2→层3→偏置。
- 突变：每 2-bit 符号 0.05 概率 ±1（反射不 wrap）；neutral 不突变；init 符号 uniform{0,1,2,3}。
- 进化：pop16、20 代、elite2、tournament3、3 episodes×300；fitness=平均净能量；所有臂同预算/同世界序列。

## 5. 对照（全部预注册）

- **贪心**：若有活跃斑块，朝其中心走一步（**主导轴**：|dx|≥|dy| 走 x，平局 x；否则 y；**已在中心 dx=dy=0→停**）；否则停。**不用 cue**。
- **cue-AR1（÷n 口径，唯一；fair cue-only 预测器）**：当前 cue 窗口内已见样本 `q_1..q_{n_t}`（n_t≤20），`q̂_t = (1/n_t) Σ_{j=1..n_t} q_j`（**分母=已见样本数 n_t**）。**窗口外保持最后一次 q̂，继续朝其移动**，直到到达（≤1 停）；从未见过 cue→停。**停条件 = torus 欧氏距离 |q̂−pos|≤1**；否则**主导轴**：|dx|≥|dy| 走 x 轴（平局 x），否则 y 轴；方向 = torus 最短 delta 的符号；**|dx|=32 平局取 +x，|dy|=32 取 +y**；**已在目标（dx=dy=0）→停**。**不用身体/当前斑块**。v1.1 的「补零至20/÷20」和 v1.2 的「窗口外停」作废（后者把手脚捆在 20 tick，结构性输给 40 tick 的贪心）。
- **oracle**：若活跃斑块→朝其中心（主导轴）；否则若 cue 窗口→朝真实 p_k（下一个，主导轴）；否则停（预生成表）；**已在目标 dx=dy=0→停**。
- **随机**：每 tick 独立均匀 {上,下,左,右,停}（移动 4/5）。
- **无行动**：恒停。
- **同维线性/随机重连/统计场/shuffle/阈值关断/成本校准**：同 Stage 0 v1.9 定义（统计场=局部 P 观测空间打乱；shuffle=局部 P 时间平移 100–500；成本校准=错误动作惩罚×2）。
- 无行动/随机**属于非预测对照集**（不是 sanity）；随机也用于 pilot 条件 1。
- **cue-ablated 非预测对照（v1.8）**：同架构但 **cue 观测置 0 + 组织输入去掉 cue_field（只 patch_field）**；用于贪心/无行动/随机/同维线性/随机重连/统计场/shuffle 的非预测版本。cue-present 版本（cue-AR1、线性+cue、C2+cue）是**预测参照**，不进 Step 1 的 max。
- **torus 最短方向平局统一**：|dx|=32 取 +x，|dy|=32 取 +y；浮点目标先比较 |dx|,|dy| 主导轴；步进方向 = 最短 delta 符号；贪心/oracle/cue-AR1 同一规则。

## 6. pilot 校准（新任务，允许新网格；不与 Stage 0 失败网格混用）

- pilot 9–13 ×3 episodes=15；**每个 episode 用独立 ep_seed=s*100+ep（s=9..13, ep=0..2）**；每点评估 **random/noaction/oracle/greedy/cue-AR1**。固定 c_maint=0.0005；网格 c_move∈{0.004,0.005,0.006,0.007,0.008,0.009} × c_cap∈{0.01,0.02,0.04}（18 点；新任务重新校准燃耗/捕获）。
- **RNG 流（冻结，逐字）**：斑块表 `SplitMix64(ep_seed ^ 0xF00D)`；cue 噪声 `SplitMix64(ep_seed ^ 0xBEEF)`；**随机臂动作 `SplitMix64(ep_seed ^ 0x5EED)`，每 tick 抽 `u=rng.next()`，动作=`floor(5u)`∈{0停,1上,2下,3左,4右}，抽序固定**。贪心/oracle/cue-AR1 在给定世界下完全确定；随机臂是唯一随机策略，其 RNG 与斑块/cue 流独立。
- **选点规则**：字典序（c_move 升、c_cap 升）取第一个同时满足：
  - 随机池化中位生存 ∈[125,175]（300 tick 的 42–58%）；
  - oracle 生存 = 15/15 全 300；
  - `gate(贪心,oracle,0.20,0.10)`，`gate(x,y,rel,abs)=(y−x)≥max(rel·|x|,abs)`；**gate 的量 = 15-episode 池化净能量均值**（不是生存）；
  - `gate(贪心,cue-AR1,0.10,0.05)`（可学性门，同量）；
  - `max(mean(贪心), mean(cue-AR1)) > 0`（**仅 pilot 预测参照 sanity**；不是主判据；max-of-means）。
  - **`max(mean(贪心), mean(无行动), mean(随机)) > 0`**（pilot 代理**非预测对照 max>0**；不含 cue-AR1；与 §7 正式可行性门对齐，避免「cue 过、非预测对照全负」的点被选中后正式门失败）。
- **回退规则**：若选中点在正式 train 可行性门（非预测 max>0 且 oracle>非预测 max+ε）失败，按字典序尝试**下一个通过 pilot 六条件的点**；全部失败才作废。不得因一个点的正式门失败而整 Stage 作废（v1.0 的自毁路径）。
- 18 点全不满足六条件⇒Stage 0b 作废（任务再重设计=新预注册，不调网格）。
- pilot 只校准能量尺度，不参与判决；选中点冻结。

## 7. 正式 train/test 与统计（同 Stage 0 v1.9）

- train 601–612；test 501–512（n=12）；不相交；C1 train 拟合；cue-AR1 无参数（固定滤波），train（best-control 选择）/test（Step1）/pilot（校准）均评估；同维线性/C2 train 进化；C2 test 冻结。
- **best-control = 非预测（cue-ablated）对照 max**：cue-ablated 的贪心/无行动/随机/同维线性/随机重连/统计场/shuffle；**cue-AR1 与 cue-present 版本是预测参照，不进 max**。
- Step1（主）：test 配对 C2 vs best-control（非预测 max）；exact sign-flip 2¹²，one-sided；ε=max(0.10×|best-control train 均值|,0.05)；α=0.025。
- Step2：test 配对 S2−S1；same 检验；ε=max(0.10×|S1 train 均值|,0.05)；α=0.025（Holm）。
- **次要预测参照（仅报告，无门）**：C2 vs cue-AR1；本任务 oracle−cue 余量 <0.05，身体增量在此 ε 下不可测；报告差值与 CI，不写结论。
- 报告 mean±sd/逐 seed/p/生存曲线；不设趋势档；条件功效如实（n=12，单边 min p=1/4096）。
- 预测信息（次，仅报告）：**动作来源 = C2/S2（主臂）**；目标=**t 之后第一个尚未出现的斑块中心**；只纳入 **t<T_last=250**（存在下一斑块）且**最近斑块存在**（t≥50）的 tick；条件变量=**最近斑块中心**（活跃或刚消失的那个）；8×8 离散；plug-in MI + 块置换（块=100）；仅 test。无未来斑块/无最近斑块的 tick 剔除。
- **C1 = 全局 16×16×2=512 维 P 场 ridge → oracle 动作 one-hot（5），λ=1，train 拟合**（与 v1.9 同的仪器；不是 59 维观测）；仅仪器/B5 诊断。
- **可行性门（train，v1.8）**：**非预测对照集 = cue-ablated 版本**的 {贪心, 无行动, 随机, 同维线性, 随机重连, 统计场, shuffle}（cue 观测置 0 + 组织输入去 cue_field；不含 cue-AR1/cue-present）。门 = `max(非预测) 净能量均值 > 0` 且 `oracle > max(非预测) + ε`；否则作废。C2 的 Step1 主判据 = 赢该 max（证明身体+cue 有用）；C2 vs cue-AR1 仅报告（本任务 cue≈oracle，身体增量不可测）。
- 计算上限：单 seed×基板 ≤10 min；Stage 0b ≤4 h；超出作废。

## 8. 反炼狱/冻结

- 世界/任务/观测/动作/基板/架构/种子/进化超参/斑块表/cue RNG 全部冻结；每格一次；不换任务/读出/基板。
- pilot 9–13 只校准；正式 501–512/601–612。
- B5 新格 train 621–632/test 521–532，自带 S1/S2，只跑一次。
- B4 后转 L3.2/重定义；禁加 seed。

## 9. 诚实先验

- 短命斑块使预测有结构性价值（不预测者在旧斑块消失后饿死）；**fair cue-AR1（窗口内更新、窗口外继续走到达，无 40 tick 上限）不再被 20 tick 捆住**，pilot 将决定双门是否可达；若 18 点全灭，Stage 0b VOID（按配额重设计，不调网格）。
- C2 仍可能只是 cue 的延迟副本——B4 是有效负结果。
- **pilot v1.6 实测（(0.007,0.010)）**：oracle=0.0325、cue-AR1=0.0391、greedy=−0.4502；cue≈oracle ⇒ 旧 formal gate（oracle>best-control+ε，含 cue）会自毁。v1.7 把 oracle 门改为只对**非预测对照**（贪心/随机重连/统计场/shuffle/无行动/随机），C2 的主挑战=赢 cue-AR1（Step1）。pilot 因此加第 6 条件（非预测对照 max>0）；首过点预计 (0.007,0.040)（greedy=+0.678, oracle=2.72）。
- 随机中位/oracle 全 300/双门可能仍不相容；若 18 点全灭，Stage 0b VOID，按配额重设计（不调网格）。
- 组织 QMC≈0.03 不作先验；本任务测的是闭环功能，不是容量。

## 10. 待 codex 裁决

1. 短命斑块/斑块表/cue/组织输入/时序/初值是否逐字可执行？与 Stage 0 v1.9 的基板/边界/仪器是否兼容？
2. 59 维观测量/597 符号/160B 基因组/线性 300 符号/突变核/对等预算算术是否成立？
3. 四个 pilot 条件（随机池化中位/oracle 全 300/双门）在短命斑块任务上是否可能同时满足？会不会又结构性空集？
4. 贪心/cue-AR1/oracle 的动作规则是否唯一、公平？cue-AR1 的 20-tick 平均是否过强/过弱？
5. train/test、best-control、exact sign-flip、ε、可行性门是否承重？
6. 还有哪些预注册必钉项/泄漏/伪影？
7. 若 PASS，第一条实现做什么；若 FAIL，只列承重阻塞。
