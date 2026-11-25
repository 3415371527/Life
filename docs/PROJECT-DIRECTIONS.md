# 项目方向计划（v1，吸收 codex 一审）

> 一审 VERDICT=FAIL，反馈已全部吸收。这是修订后的可执行路线图。
> 执行纪律：**每方向一个承重杀线 → 实现 → 送审 → 落实 → 下一方向**，逐步攻克，不留散文。

## 一审吸收要点

- 砍「自我清单」方向 4（= 把 alaya 种子打印出来，装饰非机制）。
- 合并方向 3（情绪调制采样）+ 5（好奇有界）→「自适应探索策略」。
- 补 3 条漏项：跨身体状态共享、演化-学习耦合（Baldwin）、刺激泛化。
- 方向 7 是边界不是方向，不计数。

## 方向清单（优先级序）

### 方向 1【2D 身体闭环补全】真骨架 — ✅ 已落实（2026-11-25）

**缺口**：C 只下沉情绪源（valence 来自 life），但 2D 身体的「碰到X→后果」没喂回 `associative.learn`/`consolidation.recall`，outcome 反馈链断。

**承重杀线（含隔离条件）**：全新 `Associative`、单身体（2D）、不经 Minecraft 路径；2D 身体跑 N tick 后，`associative.predict(食物)` 学出正 V、`associative.predict(石头)` ≈ 0。

**落实**：`sim.rs` 的 `Sim` 加 `associative: Associative` 字段；`step()` 里 outcome = 需求满足差分（`prev_hunger-hunger + prev_thirst-thirst + prev_cold-cold`，非 valence 差分——valence 会在 1.0 饱和，需求差分不饱和）+ `associative.learn(touching_id, outcome)`。测试 `closed_loop_learns_food_positive_rock_neutral`（隔离：全新 Associative、单身体、强制饥饿）绿。

### 方向 2【跨身体状态共享】codex 漏项，插在 1 之后 — ✅ 已攻到最高上限（机制 + 跨进程 TCP + 接线）

**缺口**：life 自称 substrate-independent，但 2D 和 Minecraft 各接各的；`associative`/`consolidation` 是否共享潜伏状态未定义——「同一生命还是两个生命」。

**承重杀线**：明确 2D 和 Minecraft 是共享一个脑（同一个实例被两个身体喂 outcome）还是各自独立脑；若共享，证明一个身体学到的身份联想能被另一个身体读到。

**已落（三层全通）**：
1. **机制层**：`SharedBrain`（`feed`/`learn`/`orient`）+ 单元测试 `shared_brain_cross_body_learning`（身体 A 喂→身体 B 读到 Avoid）。
2. **进程边界层**：集成测试 `tests/cross_body_brain.rs::two_bodies_share_brain_over_tcp`——TCP 脑服务器持共享脑，身体 A 经 TCP 喂「刺激3=危险」、身体 B 读到 Avoid（跨进程同一实例）。
3. **接线层**：`mind_server` 持 `Arc<Mutex<SharedBrain>>`（Minecraft）；observatory `Sim` 加 `feed_brain`（`step()` 里 outcome 优先经 TCP 发 mind_server 共享脑，不可达降级本地 `brain`，连接失败缓存避免拖慢 loop）。

**全仓 232 测试 0 失败 + observatory 1 测试绿**。

### 方向 3【多驱动仲裁】真骨架 — ✅ 已落实（2026-11-25）

**缺口**：mind 是单 FEP 目标（能量稳态），饿/渴/冷是观测项不进决策。

**承重杀线**：定义**紧迫度度量**（非写死序），明确 winner-take-all 还是加权和；多个需求同时告急时，仲裁结果单调于紧迫度（如濒死 > 饿 > 好奇），且这是度量的函数不是优先级表。

**落实**：`src/drives.rs`——`Drive{urgency}`、`energy_urgency`（能量赤字分数，≥阈值=0）/`hunger_urgency`/`thirst_urgency`/`cold_urgency`、`needs_to_drives`、`arbitrate`（**winner-take-all**，明确选边）。测试 3 条：`energy_crisis_beats_hunger`（濒死 1.0 > 饿 0.9，度量涌现非写死序）、`hunger_beats_safe_energy`、`arbitration_monotonic_in_urgency`（能量恢复 0→50 时赢家从能量翻到饥饿，只翻一次=单调）。**全仓 223 测试 0 失败**。

### 方向 4【演化-学习耦合（Baldwin 效应）】codex 漏项 — ✅ 已落实（2026-11-25）

**缺口**：学习喂回决策、fitness 接 evolve 是**并列**的，但「终生学习如何塑造可遗传适应/选择压」没闭合。

**承重杀线**：学习到的权重/先验影响下一代选择压（fitness）；消融学习后，演化轨迹（存活/成本/行为）显著不同。

**落实**：`evolve.rs` 加 `fitness_with_learning`（`use_full_fep=true` + λ=2，让 mind 的 alaya 慢先验**真正进决策**——原 `fitness_coupled` 用默认 coupling，alaya 是摆设）。测试 `baldwin_learning_changes_fitness`：熏习「盈余探索→危险」的 alaya vs 空 alaya，存活显著不同（学习塑造可遗传适应，消融后不同）。**全仓 224 测试 0 失败**。

### 方向 5【自适应探索策略】（原 3+5 合并）— ✅ 已落实（2026-11-25）

**缺口**：好奇度是静态参数（risk_aversion 固定），探索边界是固定 explore_cost，都不从后果学。

**承重杀线（含基线消融）**：探索温度由 `arousal` 经**连续函数**导出（非查表）；相对固定 explore_cost 基线做**消融**，证明学习出的探索边界在「何时停止探索」上显著不同。

**落实**：`src/explore.rs`——`exploration_temperature(arousal)`（连续单调，非查表）+ `AdaptiveExplorer`（探索值 RW 从后果学，`should_explore()`=探索值>0，初始乐观 0.5）。测试 3 条：`temperature_monotonic_in_arousal`（连续）、`learned_boundary_stops_after_negative_outcomes`（负后果→停止）、`learned_boundary_stop_timing_depends_on_outcome_strength`（**消融**：强烈负后果更早停、温和更晚停=边界是学出来的非固定）。**全仓 227 测试 0 失败**。

### 方向 6【刺激泛化】codex 漏项 — ✅ 已落实（2026-11-25）

**缺口**：`associative` 是精确 `stimulus_id` 匹配，无泛化/迁移——「摸到一块新石头」预测=0，而它应该借鉴「摸过石头」的已有预测。

**承重杀线**：未见过的新刺激（与已学刺激相似）能被预测（非 0），且预测随相似度单调。

**落实**：`associative.rs` 加 `predict_generalized(stimulus_id, similarity)`（按与已学刺激的相似度加权平均预测，无相似→0）。测试 2 条：`generalization_predicts_similar_stimuli`（新石头泛化到 0.5、新树到 -0.5，精确 predict 仍是 0）、`generalization_monotonic_in_similarity`（越接近 rock 预测越正、越接近 tree 越负=单调）。**全仓 229 测试 0 失败**。

### 方向 7【双向协同演化】（原「开放式」降级）— ✅ 完整版已落（K1/K2/K3）

**codex 一审裁决**：「开放式」不可证伪（无法演示无限）、无公认形式化定义，坚持是过度声明；真增量=「双向协同演化」。三条承重杀线：K1 解驱动出新环境、K2 动作分布+跨种子零假设、K3 held-out 评测。

**已落（完整版）**：
- `measure_action_distribution_seeded`（种子扰动→跨种子波动）+ `action_dist` + `cross_seed_null`（同一策略跨 N 种子距离）。
- `coevolving_curriculum`：K1 解饱和→食物减 30% 生成新环境 + K2 动作分布距离 > 跨种子零假设 95 分位 = 新策略。
- `held_out_capability`：K3 冻结评测集上的能力。
- 测试 4 条：`coevolution_env_drives_strategy_change` / `coevolution_curriculum_hardens_environment` / `coevolution_new_env_requires_new_strategy` / `held_out_capability_on_frozen_envs`。

**诚实标注**：这是「双向协同演化」（环境-解互相推），**不是**「开放式」（无限新挑战）——K3 的 held-out 集是冻结的评测基准，不是无限生成。**全仓 237 测试 0 失败**。

### （边界）【真实数据对接】不计入方向

诚实收口：量纲鸿沟 + 心身耦合无对应物，真实生物数据是下一个独立项目，不是 life 的延续。

## 执行顺序

```
方向 1（2D 闭环）→ 方向 2（跨身体共享）→ 方向 3（多驱动）→ 方向 4（演化-学习耦合）
→ 方向 5（自适应探索）→ 方向 6（刺激泛化）→ 方向 7（开放式演化，研究向）
```

每步：实现承重杀线 → `cargo test` 绿 → 送 codex 审 → 落实/修正 → 下一步。
