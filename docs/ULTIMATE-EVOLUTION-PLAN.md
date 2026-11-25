# 终极进化议程（v2，吸收 codex 一审）

> 一审 VERDICT=FAIL：v1 是 **module-first**（散装算法包装成能力），又犯了老毛病。
> v2 改为 **behavior-first**：先问「她缺哪个可观察行为」，再找最小算法补那个行为。

## 一审吸收

- 砍 P2（RL）：`act_by_free_energy` 已是价值驱动，Q-learning 只是换参数化同一目标；基线应是 FEP 不是随机。
- 砍 P3（NN）：6 种刺激用手写相似度矩阵即可，NN 是大炮打蚊子；attention/RNN 的前提（高维/时序感知流）不存在。
- 砍 P4（优化）：novelty/MAP-Elites/POET/pareto 已覆盖四维度；PSO/DE/SA/ACO 是重复造轮子。
- 砍 P5（矩阵）：6 类用 PCA/GMM 是自欺；P5 依赖 P3 的嵌入，一起塌。
- P1 只留一半：**任务分解 + 资源拓扑是真承重**；「自己实现寻路」是纯重复（复用 mineflayer-pathfinder 作商品件）。

## 唯一真承重的行为缺口

**她不会做多步任务**（砍树/造房子/种植），只会「逃命/吃/游荡」这些反射。

需要补的是**任务规划**，不是算法库：

| 能力 | 最小算法 | 杀线 |
|---|---|---|
| **任务分解**（目标→步骤序列） | HTN/GOAP 风格的简单任务树（不是 NN/RL） | 受控环境：给「造一个 3×3 木屋」目标，能分解成「砍树→合成木板→放方块」步骤并执行完 |
| **资源拓扑**（哪些资源相连/最短采集） | `kruskal`（最小生成树，已有） | 资源点图上，最小采集路径正确 |
| **寻路**（移动原语） | **复用 mineflayer-pathfinder**，不自己写 | 无（商品件） |

## 明确砍掉 / 搁置（诚实）

| 项 | 理由 |
|---|---|
| RL（qlearning/td_lambda/reinforce/actor_critic） | FEP 已覆盖；无稀疏/外生回报的需求证据 |
| NN（perceptron/rnn/lstm/attention/…） | 6 刺激用 NN 是大炮打蚊子 |
| 优化（pso/de/sa/aco/pid） | novelty/pareto 已覆盖；重复 |
| 矩阵/PCA/GMM 泛化 | 6 类自欺 |
| ipd/boids/cellular_automaton/reaction_diffusion/lsystem | 玩具模型，无承重 |

## 执行

1. **任务规划**：MC 身体加「目标→步骤」任务树 + 复用 pathfinder 作移动原语 + kruskal 作资源拓扑。
2. 杀线：受控环境里「造木屋」任务被分解并执行完。
3. 跑测试 → 送审 → 下一行为缺口。

**诚实结论**：这个「终极进化议程」其实只有一件事——**MC 任务规划**。其余「耦合 ML/RL/NN/优化」在当前 6 刺激 + FEP 已闭环的前提下，全是冗余或大炮打蚊子。若将来出现真需求（高维感知流、稀疏外生回报），再回来开相应门槛。
