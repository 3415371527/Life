你是对抗评审（第二路）。不放水。逐条结论，末行 VERDICT=PASS/FAIL。

背景（自包含）：
项目「life」= 会演化的代谢体 × 会思考的脑子，Rust，已 45 步 / 169 测试（DECISIONS 口径）。
- Genome = 2 基因（metabolism_decay_raw, instinct_threshold_raw），只控「体」。
- Mind 的认知复杂度固定：GenerativeModel 是 2 参数线性 `next = inertia*v + action_gain*trend`；VariationalInference 是单高斯递推 Kalman。
- fitness = 存活 tick 数（`fitness_coupled`，跑完整 FEP 回路 sense→perceive→act→metabolize）。
- 环境是线性稳态环：soma 能量 += eat_gain − decay；valence = energy − setpoint。最优策略是近视的「饿就吃」。

上一步已证明（tests/cost_kill_line.rs，PASS）：在「候选预测器」这个玩具上，实测成本（op count + 墙钟）接进帕累托 fitness（准确率下限 + 成本最小化）后，成本代际降 88.5% 且精度不退化，零 LLM。现在要把它接进真实 Mind/evolve。

进主线方案（待裁决）：

1. 新增 `src/cost_meter.rs`：`CostMeter` 实测一段计算的操作数（FLOPs 代理，确定性）+ 墙钟（真实消耗旁证）。
2. `Genome` 加可遗传基因 `generative_order_raw: f64`（发育钳成 `order: u8 ∈ [1,8]`，默认 1）。
3. `GenerativeModel` 加 `order`：`predict(v, effect) = Σ_{i=1}^{order} w_i·v^i + action_gain·effect`（高阶项 w_2.. 用 delta 规则学，线性动力学下收敛到 ≈0）。成本 ∝ order（算 order 次幂）。
4. `Mind` 通过 organism 继承 order（拉马克，跟现有 memory/commitment 一样）。
5. 新增 `fitness_efficient(org, food_supply, max_ticks) -> (survival_ticks, measured_cost)`：帕累托 = 存活 tick ≥ 下限（比如满 tick 的某比例）→ 最小化实测认知成本；< 下限 → 严重惩罚。保留旧 `fitness_coupled` 不动。
6. 测试：跨代 order 压缩（中位 order 显著下降）、实测成本降 ≥20%、存活不退化（匹配生存）。

逐条裁决（PASS/FAIL + 承重杀线，别和稀泥）：

命题A：复杂度旋钮选「生成模型阶数 order」是否最合适？还是该选「变分粒子数 / 预测视界」？给一个唯一推荐。

命题B：线性稳态环下，「高阶项学习到 ≈0 → 存活不因 order 变化」这个前提是否成立？会不会高阶项在学习瞬态过拟合 → 存活反而下降 → 那「成本项」就冗余了（存活本身已在惩罚高阶）。若冗余，帕累托是否还需要？

命题C：帕累托 fitness 的口径——「存活 tick ≥ 下限 → 最小化实测成本」——在现有 `fitness_coupled`（纯存活）旁新增，是否是最小侵入、不破坏 169 测试的改法？还是应该直接改 `fitness_coupled`？

命题D：实测成本的「确定性」问题——测试里必须用 op count（墙钟会抖、测试会 flaky），墙钟只做旁证。这个口径对不对？还是必须用墙钟（命题 D 的真实性判据要求 |r(实测消耗, fitness 成本项)| ≥ 0.9）？

命题E：这条主线推进，最大的「假阳性」风险是什么（即：cost 降了，但其实是别的原因，不是选择压力）？给一个消融杀线。

末行 VERDICT=PASS/FAIL。
