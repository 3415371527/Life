# 架构迁移 v2（吸收 codex 一审 5 条 FAIL）

> 一审 VERDICT=FAIL，5 条全成立。本文是修正稿。诚实标注：本项目「穷尽完善闭环」的完整范围
> **显著大于** v1 的「3 步 + 5 杀线」，其中「偶然性学习」和「身份键进记忆」是对 life crate 的实质改动。

## 一审要点（已吸收）

1. `salience = |valence| + |next_valence|` 不承重 → 改「偶然性学习」。
2. 「只是下沉」过度宣称 → 改「替换/移植」。
3. 迁移漏项 → 补齐 6 项。
4. 文本↔数值坍缩身份 → 身份键（文本/embedding）+ 评价元数据（三数）分离。
5. 杀线必要不充分 → 改受控刺激脚本。

## 修正 1：有用记忆 = 偶然性（contingency），不是情绪+后果绝对值

**判别**：记忆有用 = 刺激 `S`（身份）预测了生存后果 `O`。用 ΔP / Rescorla-Wagner 风格的相关性：

```
ΔP = P(O|S) − P(O|¬S)      // 刺激在后果前的增量预测力
```

- 摸石头：ΔP≈0（石头从不预测后果）→ 垃圾。
- 吃食物：ΔP 高（食物反复在「饱」前出现）→ 有用。
- 濒死刺激：ΔP 高（负后果）→ 有用。
- 反例堵住：中性新刺激若之后成为线索，ΔP 随经历升高（不再被 |v| 杀掉）；高后果事件里碰巧在场的无关刺激，因 ΔP≈0（不共现）不被误记。

**身份 vs 评价分离（吸收一审第 4 条）**：
- **身份键**：`stimulus_id`（文本/embedding，稳定跨运行）——「摸石头」和「摸树」各自有 ID。
- **评价元数据**：`valence / action / next_valence` 三数——只当 tag，不替代身份。
- `alaya` 保持低维（valence-bucket × action）做慢先验压缩（身份丢失是**故意的**压缩，不是 bug）；
  身份键控的偶然性学习放在**快记忆层**。

## 修正 2：诚实口径 = 替换/移植

observatory 的 2D sim（cyber-life-niche 六件套：物件/感官/动作/情绪硬编码）和 life 的 coupling 是
**两套独立实现**。迁移 = 拆掉 sim.rs 硬编码情绪 + main.rs 写死 level，换成 life 的 valence + 快记忆
（身份键）+ alaya + consolidation。明确成本：物件/动作重编码、情绪源切换、节拍对齐。

## 修正 3：补齐 6 个迁移漏项

1. **每身体 next_valence（生存/奖励函数）显式定义**：吃→饱腹+、喝→解渴+、受伤/濒死→强负、摸→0。
2. **物件/动作 → life 编码桥**：`ObjKind`（food/water/rock/tree/light）→ 识别块身份，动作（吃/喝/碰/靠）→ `Action`。
3. **节拍对齐**：coupling.step 与 2D tick（10Hz）/ Minecraft frame 的对应。
4. **SNN 时间码推进**：升级持久 Mind 必须提供时间序列（无状态反射没有时间，回忆→脉冲才成立）。
5. **mind_server 持久化 + 单/多 Mind 共享**：2D 身体和 Minecraft 身体各持 life 实例 or 共享，明确取舍。
6. **generative 接不接进两身体**：本阶段 **descope**（诚实标注：generative 仍只跑 life 内部测试，不接两身体）。

## 修正 4：杀线改受控刺激（可证伪）

废弃「memory/alaya 非空」。改为**受控刺激脚本**，注入 (摸石头)/(吃食物)/(濒死)，逐一验证：

| 杀线 | 判据 |
|---|---|
| C1 | 摸石头后 ΔP≈0 → level 0、星云不展示；吃食物后 ΔP 高 → level ≥ 2（排序与 ground truth 一致，非写死） |
| C2 | SNN 有**时间码脉冲迹**（首脉冲时延随刺激强度单调），不是只计数 |
| C3 | alaya 按 next_valence 熏习更新：摸→≈0、濒死→强负价签 |
| C4 | level 与 ΔP 单调，且**反向改变后续行为**（学了「食物→饱」后更愿趋近食物 = 闭环闭合） |
| C5 | 身份可分：「摸石头」与「摸树」在 action/valence 相同时仍两条独立记忆 |

## 迁移步骤（v2，6 步）

1. observatory 依赖切 `life`。
2. `memory::Episode` / `consolidation::MemoryItem` 加 `stimulus_id`（身份键）+ 文本身份桥。
3. 记忆 level 改「ΔP 偶然性驱动的 consolidation」（不再是写死，也不再是 |v|+|nv|）。
4. sim.rs 情绪源换成 life valence + 每身体 next_valence 定义 + 物件编码桥。
5. Minecraft 桥升级为持久 Mind + coupling.step + SNN 时间码。
6. 受控刺激杀线脚本（C1–C5）。

## 诚实标注（避免过度宣称）

- 迁移后 = 「一个脑子（life）× 两个身体，记忆分级由**偶然性**驱动、身份键进快记忆、闭环闭合」——结构耦合，非意识。
- 本阶段**不做**：真实像素识别（当前结构化 Observation）、LLM 会话记忆、跨身体共享状态、generative 接两身体（descope）。
- ΔP 是**离线/在线相关性的工程近似**，不是完整贝叶斯因果（不 claim 因果，只 claim 预测力）。
