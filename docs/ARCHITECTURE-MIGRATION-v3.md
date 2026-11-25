# 架构迁移 v3（吸收 codex 二审 5 条 FAIL）

> 二审 VERDICT=FAIL，5 条全成立。本文把「换公式」收敛为「接线已有模块 + 补一个 RW」。
> 核心自省：codex 要的东西大半已在 life crate 里（好奇/td_lambda/双读），v1/v2 是没接上，不是没这东西。

## 二审要点 → v3 修正

| 二审 | v3 修正 |
|---|---|
| ① ΔP 反例（blocking/延迟/稀疏/术语错） | **弃 ΔP，改 Rescorla-Wagner + 资格迹**（td_lambda 已有） |
| ② 读出口未定义，身份/评价分层未闭环 | **显式定义读出口**：快记忆(身份键)做识别特异性预测 + alaya 做慢先验偏置（mind.rs 已在双读，写清） |
| ③a 好奇 bootstrap 断点 | **接线已有 `aesthetics` 好奇驱动探索**（curiosity 已存在，接进采样） |
| ③b generative descope 与闭环矛盾 | **收回 descope**：generative 接进行为生成（否则闭环是空话） |
| ④ 杀线杀不了写死/反射、S/O 未配对 | **held-out + 反转测试 + 逐条件定义 S/O** |
| ⑤ 「ΔP=ground truth」过度宣称 | **诚实口径**：RW 是预测力学习，不是因果；ground truth 用 held-out 泛化定义 |

## 核心机制（v3）

### 1. 有用记忆 = Rescorla-Wagner 预测学习（不是 ΔP）

```
ΔV(S) = α·β·(λ − Σ V(S_i))   // 线索竞争：多刺激共享联想强度，blocking 天然被含
```
- **S = 身份键**（stimulus_id，物体/事件身份），**O = 生存后果**（next_valence 符号变化）。
- **资格迹**（eligibility trace，接 td_lambda）：延迟后果「摸石头→十步后死」有迹可追，不记错时间片。
- **稀疏样本**：RW 是逐步更新（每样本一小步），不像 ΔP 需要大分母；濒死稀有但每发生一次就强更新一次。
- **好奇 bootstrap**：接线 `aesthetics` 的好奇（探索效用），驱动采样——不探索就没有 RW 数据，好奇就是探索引擎（这个已有，只是接进来）。

### 2. 读出口（显式，堵住「身份丢失=故意压缩」）

```
行为读出口 = 快记忆.recall(stimulus_id)   [识别特异性：这个刺激预测什么后果]
           + alaya.bias(valence, action) [慢先验：这类效价+动作的一般倾向]
```
- 快记忆按**身份键**召回——「摸石头」和「摸树」可分，学得到「是哪个刺激预测后果」。
- alaya 做**慢先验偏置**（不做身份判别），身份判别是快记忆的活，alaya 不抢。
- 这样 alaya 的低维压缩（丢身份）是**分工**不是**缺陷**：它只负责「一般倾向」，不负责「是哪个」。

### 3. 闭环（收回 generative descope）

```
识别(快记忆, stimulus_id) → 预测(RW: S→O) → 目标(mind.derive_goal) → 动作(generative 生成)
→ 身体执行 → 后果(next_valence) → 记回(快记忆 RW 更新 + alaya 熏习) → 再识别…
```
generative 接进行为生成，否则「闭环闭合」是空话。这补上二审③b。

### 4. 杀线（held-out + 反转，可证伪）

逐条件定义 S/O：摸石头=S(rock)/O=无变化；吃食物=S(food)/O=饱(+);濒死=O(后果)，S=濒死前的动作+上下文。

| 杀线 | 判据 |
|---|---|
| D1 | **held-out 泛化**：只在 3 个刺激上训 RW，第 4 个 held-out 刺激（如水）预测正确（非写死表） |
| D2 | **反转测试**：把食物/石头的偶然性对调，不换代码，level 翻转（证明是学来的不是写死） |
| D3 | SNN 时间码脉冲迹：首脉冲时延随刺激强度单调 |
| D4 | alaya 按 next_valence 熏习：摸→≈0、濒死→强负价签 |
| D5 | 记忆反向改变行为：学了「食物→饱」后更趋近食物（好奇+效用驱动，非预置反射） |
| D6 | 身份可分：摸石头≠摸树（快记忆按 stimulus_id 召回） |

## 迁移步骤（v3）

1. observatory 依赖切 `life`。
2. `memory::Episode` + `consolidation::MemoryItem` 加 `stimulus_id`（身份键）。
3. 新 `src/rw.rs`：Rescorla-Wagner + 资格迹（复用 td_lambda），身份键控。
4. 记忆 level = RW 预测强度驱动（level 排序与 held-out 泛化一致）。
5. 接线已有 `aesthetics` 好奇 → 探索采样；generative 接进行为生成。
6. sim.rs 情绪源换 life valence + 每身体 next_valence 定义 + 物件编码桥。
7. Minecraft 桥升级持久 Mind + coupling.step + SNN 时间码。
8. held-out + 反转杀线脚本（D1–D6）。

## 诚实标注

- RW 是**预测力**学习，不是因果（不 claim 因果，只 claim「S 预测 O」的增量联想强度）。
- 「ground truth」用 **held-out 泛化**定义，不是「ΔP 即 truth」。
- 好奇驱动探索是 bootstrap 的必要件（已存在，接线）；没有好奇，RW 拿不到采样数据。
- 迁移后 = 一个脑子(life) × 两个身体，记忆分级由 RW 预测强度驱动、身份键进快记忆、闭环闭合——结构耦合，非意识。
