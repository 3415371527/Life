# 架构迁移：把「三体三分」收敛成「life 一个脑子 × 两个身体」

> 送审稿。目标是诚实回答「现在各环节都耦合了吗」——答案是**没有**，本文定义缺口 + 迁移方案 + 杀线。

## 0. 现状（三体三分，各说各话）

| 部件 | 位置 | 脑子 | 身体 | 记忆 |
|---|---|---|---|---|
| `life` crate | `D:\game\game\Life\src` | soma/mind/memory/alaya/snn/generative/evolve/coupling/consolidation（**209 测试**） | 无真实身体 | `memory.rs` 数值 Episode |
| 观测站 observatory | `Life\web\desktop` | **自己的 `sim.rs`**（2D 生态：物件/感官/动作/情绪，硬编码算情绪） | 2D 身体 | `main.rs` 文本 live-memory.json，`level` 是静态字段 |
| Minecraft 身体 | `Life\minecraft\bot\her.js` | **无脑子**，调 `life::minecraft_mind`（无状态情感反射，非完整 FEP） | Minecraft 身体 | 无 |

**三个缺口（这就是「没耦合」的具体位置）：**

1. **观测站依赖旧 crate**：`web/desktop/Cargo.toml` 依赖 `D:\ClaudeCode\cyber-life-rust`，不是 `life`。所以观测站的 2D 身体跟 `life` 的脑子完全断开。
2. **记忆 level 是孤立的**：观测站 `main.rs` 的记忆分级是静态字段（吃/喝/碰 → 写死 0/1/2），没接 `life` 的 alaya/SNN/consolidation。
3. **Minecraft 桥是浅层**：`minecraft_mind` 是「无状态情感反射」，没接 `life` 的 memory/alaya/generative/consolidation，所以不记忆、不熏习、不巩固。

## 1. 「有用记忆」的判别原理（回答「她怎么知道有用」）

**有用 = 生存后果 + 情绪强度，两条腿，缺一不可。** 形式化：

```
salience(记忆) = |valence| + |next_valence|
```

- `valence` = 当时感受（情绪强度）：摸石头 = 0（无感）、吃到好吃 = +、饿到发慌 = −。
- `next_valence` = 后果（生存后果）：吃了 → 饱（+）、探索 → 死（−）、摸石头 → 无变化（0）。

**垃圾 = 两条腿都短**（摸石头：valence≈0 且 next_valence≈0 → salience≈0 → level 0，星云不展示）。
**有用 = 至少一条腿长**（吃到好吃的：valence+ 且 next_valence+ → salience 高 → level 2；差点死：valence− 且 next_valence− → salience 高 → level 2）。

这一条**不是新机制**，是 `life` 已有的两个模块的显式化合：
- `alaya.perfume` 已经用 `next_valence` 当价签（生存后果）。
- `consolidation.recall` 已经用 valence 共振当「想起」（情绪）。
缺的只是**把 |valence|+|next_valence| 作为初始 salience 决定 level**，而不是观测站里写死的 0/1/2。

## 2. 闭环：知识块 / 识别块 / 情感记忆常识 → 预测→干→结果→还要干什么

**这是 `life` 的 FEP 回路（`coupling.step`），已经是闭环。** 迁移只是把它接进两个身体：

| 用户的「块」 | 落点（life 已有） | 现状 |
|---|---|---|
| 知识块（该干什么） | `game_knowledge`（危险/食物/方块表）+ `mind.derive_goal` + `alaya.bias`（学到的动作先验） | ✅ 已有，Minecraft 接了浅层 |
| 识别块（眼前是什么/发生了什么） | `minecraft_mind::Observation`（结构化感知）+ `game_knowledge` 表 | ✅ 已有 |
| 情感记忆常识（预测要干什么） | `memory`（情景召回）+ `generative`（预测下个效价）+ `alaya`（熏习先验） | ✅ 已有，**Minecraft/2D 未接** |
| 预测→干→结果→还要干什么 | `coupling.step` = sense→perceive→act→metabolize→remember | ✅ 已有，**只跑在 life 内部测试** |

**结论**：闭环不是要新造，是要把 `life` 的完整闭环**下沉到两个身体**，替换现在两个身体各自的「浅层反射 + 硬编码情绪」。

## 3. 迁移步骤（3 步，每步一个杀线）

### 步 1：观测站依赖切到 `life`
- `web/desktop/Cargo.toml`：`cyber-life-rust` → `life = { path = "../.." }`。
- `sim.rs`：`use cyber_life_rust::core::rng::Rng` → `life` 里的等价（或 std）。
- **杀线 K1**：`cargo build` 观测站通过，`Cargo.toml` 里无 `cyber-life-rust`、有 `life`。

### 步 2：记忆 level 从「写死」改「consolidation 驱动」
- `main.rs` 的吃/喝/碰事件，不再写死 level，而是转成数值 `Episode{valence, action, next_valence}`，喂给 `life::consolidation`：
  - 摸石头 → valence≈0、action=Explore、next_valence≈0 → salience≈0 → **level 0**。
  - 吃到好吃 → valence+、action=Eat、next_valence+ → salience 高 → **level ≥ 2**。
  - 开心 → valence 高 → **level ≥ 2**。
- **杀线 K2**：星云只显示 level ≥ 1，摸石头/喝了水这类垃圾不再出现在星云。
- **杀线 K3**：level 与 salience 单调——任何 level 0 的记忆，其 |valence|+|next_valence| < 阈值；任何 level ≥ 2 的记忆，其 salience ≥ 阈值。

### 步 3：Minecraft 桥从「无状态反射」升级到「完整 FEP 回路」
- `minecraft_mind.decide` 保持无状态（IPC 约束），但**每次决策帧把 (obs, action, next_obs) 回传给一个常驻的 `Mind` 实例**（在 `mind_server` 里持有），跑完整 `coupling.step`：sense→perceive→act→metabolize→remember。
- 这样 Minecraft 的每次吃/逃/探索都会写进 `memory` + 熏习 `alaya` + 驱动 `consolidation`（回忆→升级）。
- **杀线 K4**：Minecraft 跑 N 帧后，`Mind.memory_len() > 0` 且 `alaya` 有非零种子（证明真记忆/熏习，不再是反射）。

## 4. 诚实口径（避免过度宣称）

- 迁移后：「AYANE 的**一个脑子（life）+ 两个身体（2D 观测站、Minecraft）**，记忆分级由生存后果+情绪强度驱动，闭环已接」——这是**结构耦合**，不是「产生了意识」。
- 迁移**不做**：真实像素识别（当前是结构化 Observation，非 CV）、LLM 会话记忆（另线）、跨身体共享记忆（2D 身体和 Minecraft 身体各自跑 life 实例，暂不合并状态）。

## 5. 杀线汇总

| 杀线 | 判据 | 承重 |
|---|---|---|
| K1 | 观测站依赖切 `life` 且编译过 | 依赖迁移 |
| K2 | 星云无 level 0 垃圾 | 清理垃圾记忆 |
| K3 | level 与 salience 单调 | 有用=生存+情绪原理 |
| K4 | Minecraft 跑帧后 memory/alaya 非空 | 完整 FEP 回路接进身体 |
| K5 | consolidation 测试（回忆→升级）绿 | 回忆→升级闭环 |
