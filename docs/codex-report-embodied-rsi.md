逐条裁决如下（已对照 `her.js`、`minecraft_mind.rs`、`pipeline.rs`、`generative.rs`、`evolve.rs` 实码，不放水）。

**1. L0→L1→L2 真闭合 + error 枚举可靠？—— FAIL**
- L0→L1 可闭合：`decide()` 目前只回传标量 wellbeing 差（`minecraft/bot/her.js:1161`），动作函数全部 `catch(e){return false}`（`minecraft/bot/her.js:1596-1621` 的 `chopNearestTree`、`1653-1675` 的 `placePlanks`、`1744-1778` 的 `craftItem/craftAtTable`）。改成结构化 `OperationResult` 是真实、必要的一步。
- 但 `error` 枚举**不能可靠从 mineflayer 异常抽取**：`placeBlock` 在「目标格被占/站目标格」时服务端多数静默拒绝、客户端常不抛异常；`dig`/`pathfinder.goto` 抛的是自由文本 `e.message`（"No path"/"Timeout"），没有稳定错误码。
- 致命矛盾：`no_axe` 根本不是异常。`equipToolFor` 找不到斧子时返回 null，随后 `bot.dig(block)` 照跑，原木裸手 3 秒照样挖成功——只是慢。所以 `error_histogram.no_axe` 永远涨不出来；K2/K3 的 `no_axe` 实际来自 `context.has_axe=false`，却写进了 `error` 枚举，设计自相矛盾。
- 可靠信号只能来自**前置条件 context**（`has_axe`/`near_log`/`blockAt(target)`/goto 超时），不是异常枚举。

**2. deficiency→remedy 是查表还是真学？—— FAIL（偷换成查表）**
- `deficiency→remedy` 键值对就是 `utility_decide` 死表（`src/minecraft_mind.rs:153`）的同构物，只是把 if-else 搬进 `tool_policy` 数据里。K3 的「非硬编码」是假的。
- 要真学，`tool_policy` 不应是映射，而是**检索+评分**：候选 remedy 从 `minecraft-data` 的 `recipesFor` + 可执行动作 schema 生成，按 `E[Δsuccess_rate(action|remedy)]`（带不确定性的 bandit/后验）排序，verifier 只做客观门裁决；遗传的对象是「生成器偏好/探索温度/先验」，不是映射表。

**3. generative_order 在线性 MC 下会≈0 吗？—— FAIL（收益腿不存在）**
- 会，而且比 ≈0 更糟：`generative.rs:28-42` 的 `order` 只是对标量 `valence` 的多项式高阶项，预测目标 `next_valence = inertia·v + action_gain·effect + Σ higher[i]·v^i`。线环境下高阶项学不到收益。
- 设计声称「order 高→操作结果预测强」，但代码里 `order` **根本不对操作结果建模**，这条腿在现有模型里不存在。要非退化，预测目标必须换成条件化操作结果分布 `P(success|action, context)`，让 order 对应模型容量/上下文组合数；否则 order 永远纯成本、认知进化空转。

**4. 单个体在线 mutate+reproduce 选择压够吗？—— FAIL**
- 不够。单个体没有选择压，只有噪声爬山；`reproduce`（`src/pipeline.rs:117`）只是 `genome.mutate` 后 self 替换，本质 (1+1)-ES 或随机游走，不是进化。
- 要有效只能二选一：(a) 并行种群/多 rollout 做 μ,λ 比较；(b) (1+λ)-ES + 世界快照回滚，同一起点比较突变体。单个不可重置 MC 世界的 fitness 是时间序列，跨候选不可比，任何「代」都是假代。

**5. K4 消融在单个体下可行吗？—— FAIL（伪命题）**
- 不可行。消融需要平行对照组，「只选代谢 vs 全脑」在单活体下没有对照；交替 A/B 又混入时间/状态漂移。
- 「遗传力≈0」在单系谱里不可估（需要多系谱/种群）。K4 必须改为多种子系谱 + 可重置 MC 评估的统计，否则不是可证伪杀线，是叙事。

**6. 整体能否落地「真学」？最薄承重线？—— FAIL**
- L0+L1 是真数据+真统计，站得住；L2 是查表；L3/L4/L5 在单个体下就是「数据展示 + 写死逻辑」的翻版。
- 最薄承重线是 **K1**：≥2000 条带非空 `success` 的结构化操作结果。没有它，后面一切无信号；K1 过了，K2 才是第一道「非硬编码」关口。K3~K6 在改造前（检索式提案、种群/重放评估、重构 order 收益）不构成可裁决杀线。

VERDICT=FAIL