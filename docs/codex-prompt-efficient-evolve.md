你是对抗评审（第二路）。不放水。逐条结论，末行 VERDICT=PASS/FAIL。

背景（自包含）：项目「life」= 会演化的代谢体 × 会思考的脑子，Rust。
上几轮已把「压缩腿」（认知效率被进化选中）在**测试层**打通并终审 PASS：
- `fitness_efficient(org) -> (存活, 实测成本)`（真实操作数 predict_counted 累加）。
- `pareto_dominates` / `pareto_ranks`（NSGA-II 非支配排序）。
- 测试证明：帕累托选择下 order 6→1、成本降 81%、存活不退化；cost-OFF 对照不塌。

但**压缩腿还没接进真实进化循环**——`ga_generation`（line ~327）和 `generation`（line ~355）仍用 `fitness`（纯存活）+ `proportional_select`，只演化 `Genome`+`Soma`（体），不演化 `HeritableOrganism`（体+脑），更不看成本。

下一步方向（待裁决）：

新增一个**真实进化的高效版本** `generation_efficient`（或 `ga_generation_efficient`），把压缩腿接进主循环：
1. 演化对象从 `Genome` 升级为 `HeritableOrganism`（基因组 + 脑子，记忆/承诺/认知复杂度都可遗传）。
2. 用 `fitness_efficient(org)`（存活 + 实测成本）替代 `fitness`（纯存活）。
3. 选择从 `proportional_select`（存活占比）改为**帕累托前沿选择**（`pareto_ranks` 前沿优先，同前沿成本升序）。
4. 存活下限：真实环境存活不是恒平的，帕累托两维（存活最大化 + 成本最小化）应自然处理「低存活低成本 vs 高存活高成本」的取舍——用非支配排序，不用硬 floor。

逐条裁决（PASS/FAIL + 承重杀线）：

命题A：演化对象从 `Genome` 升级到 `HeritableOrganism` 是否必要且正确？还是应该在现有 `Genome`+`Soma` 的 `generation` 上加成本维（体侧加成本）更小侵入？给唯一推荐。

命题B：帕累托选择（`pareto_ranks` + 成本升序）接进真实进化后，会不会在「存活非恒平」时引入新问题——比如低成本但极低存活的候选混进前沿、或「存活-成本」帕累托前沿在有限种群下被噪声主导？怎么防？

命题C：`fitness_efficient` 目前每候选都新建 `Coupling` 跑完整 FEP 回路（200 tick），成本是 `fitness`（纯体）的几倍。真实进化里这是否可接受，还是要优化（比如先按存活粗筛、再对存活达标者算成本）？

命题D：接进后，用什么「承重杀线」证明压缩腿在**真实进化**（非测试层）里真的生效、且不是假阳性？给一个能一刀判死的客观判据。

命题E：这个方向会不会推翻之前 PASS 的「fitness_coupled 逐字节不动」约定（第 45 步不变量）？还是新增函数、旧函数原样保留更安全？

末行 VERDICT=PASS/FAIL。
