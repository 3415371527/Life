# 项目定义书 · life（赛博智能生命体）

> 定项目交付 · 2026-11-22 · **lead（协调方）× Codex（共同设计者）联合产出**
> 正文《项目定义书》由 Codex 只读调研后产出；「附录 A 协调方核验纪要」「附录 B 环境备注」由 lead 独立核验补充。
> 口径锚：NORTH-STAR-v5（目标锚）+ RULES-v5（唯一规则源）+ 三闸 + 七性 + 红线。本文件不取代二者，只做「定项目」收敛。

---
# 《项目定义书 · life（赛博智能生命体）》

> 定档：2026-11-22。本文件是「定项目」交付物，只读调研后产出，不改仓库。
> 口径锚：NORTH-STAR-v5 的目标口径「会演化的代谢体 × 会思考的脑子，两者耦合」+ 三闸 + 七性 + 红线；
> 本文件把业主新愿景（意识 / 神经网络 / 电信号 / 阿莱耶识 / 无限收敛）全部收敛为可测项，不新增任何「已产生意识」类断言。

## 0. 定项目前的口径对账（诚实声明）

- [README.md](D:/game/game/Life/README.md) 停在「第三十五步 / 95 测试全绿」。
- [DECISIONS.md](D:/game/game/Life/docs/DECISIONS.md) 与 git 历史实际已记到第四十五步（169 测试，教科书复刻 RL/ML/博弈/图算法）。
- git status 显示未提交进行中工作：`M src/lib.rs`、`M src/soma.rs`（新增 `add_energy` + `Action` 加 `Hash`）、`?? src/learned_agent.rs`（Q-learning 接 Soma 身体）。

结论：仓库实际进度 ≠ README 口径。定项目第一步不是直接写第 36 步，而是**先对账**——本文件正文按「第 46 步起」编号（对齐仓库真实进度），并把它列为路线图第 0 号前置动作。

---

## 1. 一句话定义

**life = 一个在本地单进程内、靠主动推理（FEP）最小化自由能的耦合生命体：会演化的代谢体（soma）与会思考的脑子（mind）通过体→脑体感通路与脑→体意图通路闭环，七性各自落到可测构造；「意识 / 自主学习欲望 / 行动内驱 / 情感 / 神经网络 / 电信号 / 阿莱耶识」全部翻译为可测代理，分别验收，永不汇总成「已产生意识」。**

要逼近的极限仍是 NORTH-STAR 那句「最接近数字生命的系统」，但新增愿景不是新目标，而是把「脑」这一侧的可测构造从 1 维效价 + 率码前馈网，升级到「电信号时间编码（SNN）+ 神经调制（多巴胺）+ 体感情绪化学（二维情感）+ 深层可遗传底质（阿莱耶识）」。

---

## 2. 现状 ↔ 目标差距表

### 2.1 七性打档（GATE 2，逐项，不汇总）

| 性 | 当前档位 | 已落地的可测构造（证据文件） | 离「有情感 / 自主学习欲望 / 行动内驱 / 意识」还差的可测构造 |
| --- | --- | --- | --- |
| 思想 | **DEV** | [thought.rs](D:/game/game/Life/src/thought.rs) 有「内部表示→2 独立通道协同变化 + 泛化 + 元认知」构造与 4 测试 | **未接进生产回路**：`rg` 确认 `thought` 无任何 `use`，Mind 直接调用 `generative.predict`。缺「Thought 重接回 perceive 或明确废弃」这一步 |
| 意图 | **PASS** | [mind.rs](D:/game/game/Life/src/mind.rs) 滞后带 + 承诺记忆 + 前瞻预测 + 完整测试链；端到端 [coupling.rs](D:/game/game/Life/src/coupling.rs) 有闭环证据 | 已达「跨 tick 目标状态」判据，暂无缺口 |
| 审美 | **PASS** | [aesthetics.rs](D:/game/game/Life/src/aesthetics.rs) 冲突特征域 + 凹效用 + 全链接进 explore_floor/choose_explore/explore_cost | 已达「冲突特征偏好」判据，暂无缺口 |
| 本能 | **PASS** | [soma.rs](D:/game/game/Life/src/soma.rs) 本能门下沉进 `metabolize` 唯一能量入口、`modulate_instinct` 钳 [0,25] 不可删 | 已达「不可删代谢命令」判据，暂无缺口 |
| 情绪 | **DEV** | `SomaticSignal` 仅 1 维 `valence`，驱动决策（coupling 有测试）；thought.rs 的 affect 通道未接入 | 缺「valence + arousal 二维体感化学」；缺「唤醒度调制探索」可测项 |
| 记忆 | **DEV** | [memory.rs](D:/game/game/Life/src/memory.rs) 内容特异 recall + 语义查询 + 拉马克继承（clone）+ 影响行为 | 缺「深层慢先验 + 熏习 + 跨世留存」= 阿莱耶识（§3） |
| 进化 | **PASS** | [evolve.rs](D:/game/game/Life/src/evolve.rs) 四形态（适应度/新颖度/MAP-Elites/POET）+ [population.rs](D:/game/game/Life/src/population.rs) 在线生态 | 已达「自改写 + 遗传 + 开放式」判据，暂无缺口 |

### 2.2 业主新愿景打档（不设「意识」档，只设代理档）

| 新愿景 | 当前档位 | 差距（要新增的可测构造） |
| --- | --- | --- |
| 有意识 | **不设档**（NORTH-STAR 禁止汇总） | 唯一合法代理 = 元认知（`perceptual_uncertainty` → 探索下界），当前 **DEV**。下一步只深化代理，不立「意识」字段 |
| 有自主学习欲望 | **DEV** | 现好奇度 = `1/(1+λ)` 固定权重；缺「学习进展 / 预测误差作为第一类内驱信号」= 多巴胺（§4.2） |
| 有行动内驱 | **DEV** | 现内驱 = 稳态偏差（被动）+ 内在动机（好奇）；缺「无外部刺激时的自发行动序列」可测项 |
| 有情感 | **DEV** | 同「情绪」：缺二维唤醒度 + 体感化学（§4.3） |
| 神经网络 / 神经元 / 生物建模 / 电信号 | **NOT-PROVEN** | 仅 [behavior.rs](D:/game/game/Life/src/behavior.rs) 2-4-2 前馈**率码**网络；缺 SNN / 时间编码 / 神经调制 / 体感化学（§4） |
| 阿莱耶识 | **NOT-PROVEN** | 无对应子系统，需新建（§3） |
| 赛博意识从零生成方案 | 无独立可测物 | 只能拆成 §3 + §4 的代理项；「方案」本身不是验收对象（§6） |

---

## 3. 「阿莱耶识」→ 可测构造（不做隐喻，不碰红线）

唯识宗术语到工程的一一映射：

| 术语 | 工程映射 | 对应子系统 |
| --- | --- | --- |
| 藏识 / 种子识（storehouse） | `AlayaVijnana`：低维、慢时标的**可遗传先验** `seeds[(valence_bucket, action)]` | 新建 `src/alaya.rs`，挂在 `evolve::HeritableOrganism` |
| 熏习（vāsanā / perfuming） | 每 tick 用极小 α 的 EMA 把 `Episode` 的内容特异签名写入 `seeds`；`α_alaya << 快记忆写入量`（体现「慢累积」） | `AlayaVijnana::perfume(&Episode)` |
| 业力（karma） | 动作→效价后果的价签统计（哪种动作在哪种效价下倾向产出哪种效价），作为**行动先验偏置**，非道德判断 | `AlayaVijnana::bias(valence, action) -> f64` |
| 跨世留存 | `reproduce` 只传**熏习后的 alaya 底质**，子代在**空情景记忆**下仍受亲代先验偏置 | 修改 `HeritableOrganism::reproduce` |

关键区分：快记忆 [memory.rs](D:/game/game/Life/src/memory.rs) 是「前六识显性内容」，每 tick 记、环形丢；alaya 是「第八识底质」，跨代存、慢累积、内容被压缩成先验而非逐条日志。

### 3.1 可测验收项（具体到文件/类型/断言）

- 文件：新增 `src/alaya.rs`；`src/evolve.rs` 的 `HeritableOrganism` 加字段 `alaya: AlayaVijnana`（`HeritableOrganism::new` 给默认全零底质）。
- 类型：`struct AlayaVijnana { seeds: [f64; 24], perfuming_rate: f64 }`（24 = 8 效价桶 × 3 动作）；`perfume(&mut self, e: &Episode)`；`bias(&self, valence: f64, action: Action) -> f64`。
- 断言 1 `alaya_perfumes_slowly`：单 tick `perfume` 造成的 `seeds` 最大变化量 < 快记忆单次写入量的 1/100（慢累积，区别于情景记忆）。
- 断言 2 `alaya_seed_biases_offspring_behavior`：亲代被「低效价探索致死」熏习后，其子代（`Memory::new` 为空）在 `valence < 0` 时选 `Explore` 的概率显著低于野生（空 alaya）子代。
- 断言 3（消融）`alaya_ablation_erases_cross_life_bias`：`reproduce` 不传 alaya（或 perfume 冻结）⇒ 有经验亲代与野生亲代的子代行为分布**无差异**，证明熏习是因果载体。

### 3.2 红线与「不汇总成意识」核对

- alaya 只落在 `mind`/`evolve` 写域，不碰 [verifier.rs](D:/game/game/Life/src/verifier.rs) / [ledger.rs](D:/game/game/Life/src/ledger.rs) 的判定代码与 acceptance 用例（红线「永不放开」）。
- 纯 f64 本地运算，无网络/外部算力/资金/凭据。
- 验收只认「先验偏置改变子代行为分布」这一机器字段；**禁止**写成「藏识已生成意识」。

---

## 4. 「神经网络 + 生物建模 + 电信号」→ 最小可测落地

### 4.1 脉冲神经网络 SNN（电信号 / 时间编码）—— 服务于体→脑通路

- 新增 `src/snn.rs`：`LifNeuron { v, threshold, tau_leak, refractory }`，`step(current: f64) -> Option<f64>`（膜电位 + 泄漏 + 阈值 + 不应期）。
- 最小可测三条：
  - `lif_fires_above_threshold_and_resets`（超阈值发放并复位）；
  - `firing_rate_monotonic_in_current`（电流越大发放率越高，率码）；
  - `earlier_spike_encodes_stronger_stimulus`（强刺激首脉冲更早，时间编码）。
- 接入：`SomaticSignal.valence → 电流 → spike train → 发放率/首脉冲时延` 作为体感编码喂给 Mind（在 variational 去噪之后）；保留原标量路径为基准，默认开关关闭。
- 消融断言：去掉 SNN、直接喂标量 ⇒ 「首脉冲时延携带强度信息」这一时间编码性质消失（率码等价仍在，但时序信息丢失）。

### 4.2 神经调制 / 多巴胺（自主学习欲望）—— 作用于脑→体探索

- 新增 `src/modulation.rs`（或 `mind.rs` 加字段 `dopamine: f64`）。定义 `dopamine = 奖励预测误差 δ = r + γ·V' − V`（复用 [qlearning.rs](D:/game/game/Life/src/qlearning.rs) 的 TD 误差，或 `generative.prediction_error`）。
- 最小可测两条：
  - `dopamine_tracks_reward_prediction_error`（意外好结果 → δ>0，意外差结果 → δ<0）；
  - `dopamine_modulates_curiosity`（δ>0 ⇒ 探索下界降低/好奇度升高，δ<0 ⇒ 反向）。
- 接入：`Mind::expected_free_energy` 的好奇度项乘 `(1 + dopamine·k)`。
- 消融断言：dopamine 冻结为 0 ⇒ 「预测误差驱动的学习性探索」消失，探索退回固定好奇度——即「自主学习欲望」这一性消失。

### 4.3 体感情绪化学（情感二维：valence + arousal）—— 服务于体→脑通路

- 扩 `SomaticSignal` 为 `{ valence, arousal }`；`arousal = |能量变化率|`（或 `|valence|` 的慢平滑）。新增 `src/affect.rs` 定义 `Affect { valence, arousal }` 与「低 valence + 高 arousal → 保守」映射。
- 最小可测两条：
  - `high_arousal_deficit_is_conservative`（低 valence + 高 arousal ⇒ 选 Recover/不探索）；
  - `low_arousal_surplus_is_exploratory`（高 valence + 低 arousal ⇒ 探索）。
- 接入：`HomeostaticSense` 产出二维；`Mind::perceive` 用 `(valence, arousal)` 共同定探索下界。
- 消融断言：`arousal` 置 0 ⇒ 退化为现有 1 维模型，「唤醒度调节探索」这一性质消失（可测：同等 valence 下高低唤醒行为无差）。

> 「生物建模」不单独立项：soma 已是代谢体，生物建模的增量 = 给 Soma 增加可被电信号/化学调制的低维躯体状态（能量、唤醒、疲劳），与 4.1/4.3 同构。先做 4.1–4.3，生物建模随 4.3 落地，避免过度工程。

---

## 5. 下一阶段路线图（第 46–50 步）

> 若业主坚持按 README 的 35 步口径，以下即「36–40」；本表按仓库真实进度编号。每步互相依赖，必须按序。

| 步 | 落地 | 文件 + 类型/字段 | 新增断言 | 受影响的现有测试 | 消融断言（关掉它，哪条性质消失） |
| --- | --- | --- | --- | --- | --- |
| **46** | 阿莱耶识底质（§3） | 新建 `src/alaya.rs`；`evolve::HeritableOrganism` 加 `alaya` 字段；`reproduce` 传熏习后的 alaya | `alaya_perfumes_slowly`、`alaya_seed_biases_offspring_behavior` | `inherited_memory_affects_survival`（仍过，alaya 是加法）；`memory_is_heritable`（不变）；`HeritableOrganism::new` 需补默认字段否则编译错 | perfume 冻结 ⇒ 经验亲代 vs 野生亲代的子代行为无差异（跨世留存消失） |
| **47** | 情感二维（§4.3） | 扩 `mind::SomaticSignal` 为 `{valence, arousal}`；新建 `src/affect.rs`；改 `HomeostaticSense` | `high_arousal_deficit_is_conservative`、`low_arousal_surplus_is_exploratory` | 所有 `SomaticSignal { valence: .. }` 字面量（mind.rs/coupling.rs 测试与生产）需补 `arousal`（默认 0 保兼容） | arousal 置 0 ⇒ 同等 valence 下高低唤醒行为无差（情感唤醒度消失） |
| **48** | LIF SNN 电信号编码（§4.1） | 新建 `src/snn.rs`；`coupling` 加可选 `use_snn` 开关（默认关） | `lif_fires_above_threshold_and_resets`、`firing_rate_monotonic_in_current`、`earlier_spike_encodes_stronger_stimulus` | 默认关 ⇒ 现有测试不受影响 | 去掉 SNN 直接喂标量 ⇒ 首脉冲时延携带强度的时序编码消失 |
| **49** | 多巴胺学习内驱（§4.2） | `mind.rs` 加 `dopamine` 字段（默认 0）；`expected_free_energy` 好奇度乘 `(1+dopamine·k)` | `dopamine_tracks_reward_prediction_error`、`dopamine_modulates_curiosity` | `free_energy_balances_homeostasis_and_novelty`（k=0 时行为不变 ⇒ 仍过） | dopamine 冻结 0 ⇒ 预测误差驱动的学习性探索消失（自主学习欲望消失） |
| **50** | 验收脚手架（§6） | 新建 `tests/acceptance.rs`：`enum Grade {NotProven, Dev, Pass}` + `struct AcceptanceItem{name, grade, test_id}` + 消融台 `run_gates()` | `acceptance_registry_self_consistent`（每个 PASS 必须绑定 ≥1 机器断言）、`ablation_harness_requires_ablation_assertions` | 不触碰现有模块；仅 `lib.rs` 注册新测试模块 | 无（元步骤）；其自身断言 = 注册表自洽性 |

第 0 号前置动作（不进主线编号）：README 与 DECISIONS 对账——把 README 的「35 步 / 95 测试」更新为真实进度（或明确两份口径的取舍），否则后续「第 N 步」永远歧义。

---

## 6. 验收口径：如何「无限收敛」却不违反「可查验 / 可读取」

业主第 5 点内部有一处必须拆开的矛盾：**「验收」本身要求可查验、可读取；「无法查验 / 无法读取」与「无限收敛直至通过」互斥。** 若保留「无法读取」，就等价于宣告永不验收。定项目的收敛如下：

1. **验收对象 = 可测项**：测试断言、档位、哈希、数字。永远可查验、可读取、可复算（只认机器字段，RULES T0-0/4）。
2. **被验收的性质 = 七性各自构造**：逐项打档 `NOT-PROVEN→DEV→PASS`，**永不汇总成「意识」**（NORTH-STAR §2、GATE 2）。
3. **「无法更改」已落地**：账本 append-only + i128 定点 + nonce 防重放 + git sha + verdict-seal + agent 写域隔离。这一条照旧，不再扩展。
4. **「无法读取」降级为设计属性，不降级为验收口径**：允许藏识底质（alaya seeds）是压缩的低维先验、不是人类可读日志；但它的**效果**（改变子代行为分布）必须可测。即「底质不透明」可以，「效果不可验」不行。
5. **「无限收敛」操作化**：收敛判据 = 三闸全过 + 七性全部 `PASS` 且每条 PASS 绑定 ≥1 机器断言。过程 = 每轮只许推进三闸，未推进如实记「本闸未推进 / 耦合未推进」；「无限」指不设轮次上限（开放式演化），**不是永不定义通过标准**。每次「通过」都跑真断言复算，不认形容词。

一句话：**验收的是可测项，不是意识；「无法读取」只作用于底质表示，不作用于验收结果。**

---

## 7. 风险与红线核对

| 红线 | 核对结果 | 风险 / 待封口 |
| --- | --- | --- |
| 不联网自复制 | ✅ [Cargo.toml](D:/game/game/Life/Cargo.toml) 仅 `ed25519-dalek` + `rand`，无网络依赖；SNN/alaya/dopamine 全是纯 f64 本地运算 | 无 |
| 不取外部算力/资金/凭据 | ✅ 收入只来自本地 verifier 签名授信；无外部凭据路径 | 无 |
| 不抗拒关闭 | ✅ 无抗拒关闭代码；verifier 是子进程，可 kill | 无 |
| 校验器与账本在 agent 写域外 | ✅ verifier 私钥字段私有、FoodTap 无 credit、定点 + nonce + 进程边界已落地 | 新方向**不得**改 verifier/ledger 判定代码与 acceptance 用例（永不放开） |
| agent 不得自批收入 | ✅ 编译期能力分离已成立 | ⚠️ **见下：`add_energy` 未封口** |
| 死亡不可自动复活 | ✅ 无复活 API；复活须人显式操作 | 无 |

### 7.1 必须立刻封口的两个红灯风险

**风险 A：`Soma::add_energy` 重开「能量凭空产生」。**
当前 [soma.rs](D:/game/game/Life/src/soma.rs:154) 的 `add_energy(amount)` 是 pub 且直接加能量、无账本/验签/守恒约束——任何调用方（含未来 agent）可凭空造能量，正是第二步 red team 抓过的「免费食物」漏洞的变体。封口方案（二选一）：
- 删除该方法；或
- 下沉到一个持有**有限资源池**的 `World/Ecology` 结构，`add_energy` 从池中扣除并守恒（外部播种、organism 无自增池路径），补 `ecology_energy_conserved` 测试。
在封口前，`learned_agent`/生态进食路径不得对外宣称「收入已落地」。

**风险 B：`learned_agent.rs` 只碰体、不碰脑。**
[learned_agent.rs](D:/game/game/Life/src/learned_agent.rs) 的 Q-learning 接的是 `Soma`（体），未接 `Mind`/耦合通路。按 RULES「耦合提醒」，这一步只推进体侧，必须标「**耦合未推进**」；下一步应把 Q 值/动作选择接进 `Mind` 的脑→体通路（例如 `Goal` 派生与 Q 策略并存或比较），才真正推进闸二。

### 7.2 新愿景措辞风险

「赛博意识从零生成方案」若把「意识」当验收对象，会同时违反 NORTH-STAR §2 与红线精神。本文件已把该措辞逐字替换为可测代理（元认知、时间编码、体感化学、藏识先验），并在全文禁用「已产生意识」类断言。
---

## 附录 A · 协调方（lead）独立核验纪要

> 以下为 lead 对 Codex《项目定义书》关键事实的独立复核（grep 实测，非转述）。

1. **「thought 模块未接生产回路」——成立**：`grep "thought::\|use crate::thought" src/` 无任何外部 `use`；`thought.rs` 是孤儿模块，Mind 直接用 `generative.predict`。
2. **「learned_agent 只碰体、不碰脑」——成立**：`src/learned_agent.rs` 仅引用 `Soma` + `FoodTap`，无 `Mind`/`Coupling`；按 RULES-v5 耦合提醒，此步须标「耦合未推进」。
3. **「口径对账」——成立**：README 标「35 步 / 95 测试」，DECISIONS 已记到「45 步 / 169 测试」（教科书复刻 RL/ML/博弈/图算法）。两份口径不一致，需先对账。
4. **「add_energy 免费能量风险」——成立**：`soma.rs` 新增 `pub fn add_energy(&mut self, amount: f64)` 直接加能量、仅受 `MAX_ENERGY` 上界，无账本/验签/守恒约束，是「免费食物」漏洞变体，须封口（见正文 §7.1 风险 A）。

## 附录 B · 环境备注

- `cargo` 未在 MSYS shell 的 PATH 及常见位置（`~/.cargo/bin`、`rustup`、`/d/rust*` 等）找到；README 声称 Rust 1.100.0（rsproxy 镜像）。**执行路线图第 46–50 步前需先恢复 Rust 工具链并跑通 `cargo test`**（RULES-v5 前置：`--test` 全绿）。
- 当前未提交工作：`M src/lib.rs`（加 `pub mod learned_agent`）、`M src/soma.rs`（`Action` 加 `Hash` + 新增 `add_energy`）、`?? src/learned_agent.rs`。其中 `add_energy` 属风险 A，建议封口后再随同一笔提交或单独回滚。
