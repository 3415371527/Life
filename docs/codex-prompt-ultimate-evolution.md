你是对抗评审（第二路）。不放水。逐条结论，末行 `VERDICT=PASS/FAIL`。

【硬约束】纯文本裁决：禁止执行任何命令、禁止读文件、禁止调用 MCP。所有依据已含在下文，直接裁决。

背景：项目 life crate（Rust，237 测试，59 模块）。核心生命体已闭环（soma/mind/memory/alaya/associative/consolidation/snn/evolve/drives/explore/pipeline，七方向全落实）。但有约 30 个「复刻阶段」写的**散装算法模块**（qlearning/rnn/pso/pathfinding/…），各有测试但没接进进化/认知循环。我要制定「把算法库耦合进进化」的分阶段路线，先送审。

我拟的 6 阶段（详见 ULTIMATE-EVOLUTION-PLAN.md，这里摘要）：
- **P1 图算法→MC任务**：pathfinding(Dijkstra/A*) 接 MC 寻路/砍树/造房子任务规划；kruskal 接资源最小连接。杀线 K1=最短路径正确避障 + 任务可分解执行完。
- **P2 RL→动作学习**：qlearning/td_lambda/reinforce/actor_critic 接 MC 动作选择。杀线 K2=学到的策略存活/效率显著高于随机基线，消融回落到随机。
- **P3 NN→感知表征**：attention/rnn/lstm 把结构化感知编码成语义表征喂 associative；perceptron/logistic_regression 做危险/食物分类。杀线 K3=表征让相似刺激更近 + 分类显著高于随机。
- **P4 优化→演化搜索**：pso/differential_evolution/simulated_annealing 替代/增强 novelty/pareto；aco 接路径。杀线 K4=同预算下优化算法适应度 ≥ 现有搜索。
- **P5 矩阵→associative泛化**：标量 similarity 升级为矩阵/嵌入 similarity（PCA/GMM 特征空间）。杀线 K5=矩阵相似度 held-out 预测误差更低。
- **P6 密码学**：ledger/verifier 已接，不做。
- 搁置：ipd/boids/cellular_automaton/reaction_diffusion/lsystem（除矩阵用途）——玩具模型，与进化认知无直接承重。

逐条裁决（不放水）：
1. **P2 是否「换汤不换药」？** mind.rs 已经有 `act_by_free_energy`（FEP 主动推理 = 一种价值驱动的动作选择）。把 qlearning/td_lambda 接进动作选择，是不是把「自由能最小化」换成「Q 值最大化」，而两者在这个环境里等价？还是 RL 提供了 FEP 没有的东西（比如从真实回报学、而非从预测效价算）？若等价，P2 是不是装饰？
2. **P3 是否「装饰」？** associative 现在是「stimulus_id → 标量 V」，泛化靠标量 similarity（已接 predict_generalized）。升级成 NN 嵌入表征，是真的提升泛化，还是「把简单问题复杂化」？在只有 6 种刺激（食物/水/石头/树/光/荆棘）的环境里，NN 表征是不是用大炮打蚊子？
3. **P4 是否「重复造轮子」？** evolve.rs 已经有 novelty archive + MAP-Elites + POET + pareto。把 pso/differential_evolution 接进演化搜索，是不是「用另一个优化器替代已有的优化器」，没有本质增益？还是它们解决了一个 novelty/pareto 没解决的问题？
4. **P1 是否是唯一「真承重」的？** MC 任务规划（砍树/造房子）确实是缺口，pathfinding 接进去是直接价值。但 mineflayer-pathfinder 已经有 A* 寻路——用 life 的 pathfinding 替代它，是「自己实现一个寻路器」还是「重复」？真正的价值是不是「任务分解（目标→步骤）」而不是「寻路算法本身」？
5. **优先级对不对？** 我排 P1→P2→P3→P4→P5。有没有该砍的、该提前的、该合并的？
6. 整体：这个「终极进化议程」作为路线图，是诚实可执行，还是又犯了「散装算法包装成能力」的老毛病？

末行 VERDICT=PASS/FAIL。
