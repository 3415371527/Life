先给核验结论，再逐条裁决。

## 核验结论（承重前提）

我在可读范围内（D:\codex、D:\space、D:\ClaudeCode、C:\Users\34153 及 tar.gz 备份）全文检索了 `fitness_efficient`、`pareto_dominates`、`pareto_ranks`、`HeritableOrganism`、`predict_counted`、`fitness_coupled`、`proportional_select`、`ga_generation`，**全部零命中**。唯一命中的 Rust 工程是 `D:\ClaudeCode\cyber-life-rust`，实际存在的符号是：`Genome { tuning }`（identity.rs:28）、`Individual`（identity.rs:50）、`rank` 选择（core/selection.rs）、`Predictor`（mind/predict.rs）、`energy_from_prediction`（coupling/metabolism.rs）。没有 `Soma`、没有 `Coupling` 结构体、没有 `generation`/`ga_generation` 同名函数，选择也不是 `proportional_select` 而是 `rank`。

也就是说：命题里「上几轮已把压缩腿在测试层打通并终审 PASS」以及「ga_generation/generation 仍用 fitness+proportional_select」这两个前提，在本环境**不可核验**。一个声称要「接进真实进化循环」的裁决，如果连真实循环里那批符号都找不到，承重地基就塌了。以下裁决按「假设该状态确实存在」给技术判定，但总门由核验缺口 + 具体设计缺陷共同决定。

## 逐条裁决

**命题A — FAIL（唯一推荐：不要升 `HeritableOrganism`，走更小侵入）**
「脑子可遗传」不等于「把基因型换成新对象类型」。只要脑子的记忆容量/承诺槽数/认知复杂度是 `Genome` 编码出来的（`cyber-life-rust` 里已经是 `Genome{...} → weights_from_genome` 这条链），那体+脑就都能从 `Genome` 确定性物化，现有 `Individual` 已能承载「体+脑」表型。正确且最小侵入的做法是：**继续演化 `Genome`，把物化步骤扩成体+soma+mind，再给目标加成本维**。唯一需要引入「直接演化的脑状态」的情况是：脑状态是终生习得、非基因组推导——而那时你要先回答是拉马克式继承还是鲍德温效应，这是另一个设计决策，不能悄悄塞进 `HeritableOrganism`。命题里「升级是必要且正确」不成立，推荐「加成本维」这条路。

**命题B — FAIL（「不用硬 floor」正是必现 bug）**
成本有下界（死候选 cost 可趋近 0）。在两目标 `(max survival, min cost)` 下，`survival=0 且 cost=0` 的候选**必然非支配**——没人能在 cost 维上严格赢它，它在 survival 维上也不输给任何 cost 更高者，于是永远稳坐第 0 前沿。有限种群 + 单次噪声评估只会放大它：前沿选中的是「恰好抽到最低成本」的幸运样本。防法三选一或组合：(a) 生存可行性门（survival>0 或 ≥ 基线下限）再进 Pareto；(b) 把 cost 归一化成 cost/survival 或「存活前提下的人均成本」；(c) 字典序：先 survival 最大，再在近同 survival 内 cost 升序，辅以 ε-支配 + crowding distance。「低存活低成本 vs 高存活高成本自然被非支配排序处理」这句话在无下界、连续两目标下才对，在有界的死候选场景下是错的。

**命题C — PASS（两段评估是对的，而且它同时修 B 的可行性门）**
「每候选新建 `Coupling` 跑满 200 tick」若真是 fitness 的数倍，且脑的记忆规模本身在进化中会涨（高记忆=高成本=高 eval 时间），这是个会被进化自己放大的成本炸弹。先按**同一生存判据**粗筛、只对达标者算实测成本，方向正确，且粗筛天然充当 B 的可行性门。附加要求：粗筛与精筛必须用同一生存判据、同种子，否则引入选择偏置；「几倍」要先实测（≤3x 可接受，≥10x 必须筛），不能凭感觉。

**命题D — PASS（但一刀判死必须写成「ON vs OFF + 种子平均 + 置换对照」）**
一个能被一刀判死、且排除假阳性的判据：真实循环里，cost-ON 与 cost-OFF（选择只看 survival，其余同种子同参数）双跑 ≥10 个独立种子。判 PASS 当且仅当：(a) cost-ON 终代种群实测成本（真实 `predict_counted`）显著低于初始代、且显著低于 cost-OFF 终代；(b) cost-OFF 终代成本**不**下降或降幅显著更小；(c) 把各候选成本标签随机置换后再跑，成本**不**降（否则是度量漂移而非选择压力）；(d) cost-ON 的 survival 相对 cost-OFF 不退化（差值在噪声带内）。四条缺一即 FAIL。只用「成本降了」一条不够——那可能是中性漂移。

**命题E — PASS（新增函数、旧函数原样保留是对的，但必须隔离状态）**
方向与「fitness_coupled 逐字节不动」不冲突：新增 `generation_efficient`/`ga_generation_efficient`，旧 `generation`/`ga_generation` 一个字节不动，是安全做法。承重杀线在这里：**新路径必须与旧路径状态隔离**。若 `predict_counted` 是全局/静态可变计数器，新路径一旦进真实循环就会污染 `fitness_coupled` 的观测，旧路径字节不动也白搭。所以判 PASS 的条件是：`fitness_efficient` 用独立计数器或在入口清零，任何共享可变状态都要显式列出并证明互不干扰。

VERDICT=FAIL