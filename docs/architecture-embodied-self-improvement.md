# 具身自我改进回路（Embodied Self-Improvement Loop）——设计稿

> 目标：让 AYANE 的「真大脑」在感受/操作/体验 MC 世界时，知道自己的操作哪里不足，
> 并通过 RSI 提案补工具、通过作用在脑本身的进化优化认知/记忆/工具/运动原语。
> 定位：**续（闭合回路），不推翻**。六大线三耦合的原语（FEP/alaya/associative/verifier/cost_meter/Genome/RSI）已齐，缺的是「操作结果 → 脑」这条线。

## 0. 现状缺口（一句话）

大脑输入只有 `{food,thirst,cold,threat, 标量 outcome}`，产出 3 个粗目标；11 个动作是 `utility_decide` 写死的效用表。**每个动作的成功/失败/错误签名在 JS 里（try/catch、console.log）却被丢弃，从未回流进脑。** 所以脑学不到「我砍树失败因为没斧子」「我放方块失败因为站在目标格上」——这是「零收益」的根。

## 1. 数据流总览

```
MC 世界 → her.js 感知 → 操作(11动作)
                          │ 执行
                          ▼
              操作结果 OperationResult{action,success,error,cost,context}
                          │ (NEW: 结构化反馈，非标量)
                          ▼
              mind_server  ── feed ──► 操作自我模型 self_model
                          │                │ 累计 动作→成功/错误直方图
                          │                ▼
                          │           不足 deficiency("chop","no_axe")
                          │                │
                          │                ▼
                          │           RSI 提案 "造斧子" ──► verifier 客观门 ──► 执行补救
                          │                │
                          ▼                ▼
              FEP 脑(认知阶 order) ◄── 脑参数 Genome{记忆率,学习率,效用权重,工具策略,order}
                          │ 在线 mutate + reproduce
                          ▼
              fitness = 真实MC{存活+任务+资源效率+工具获取}（从操作结果算，非模拟）
```

## 2. 五层设计（每层：组件 + 数据 schema + 承重杀线）

### L0 操作结果反馈通道
- 改 `her.js`：每个动作执行后返回结构化 `OperationResult` 回传 `mind_server`。
- schema：
```json
{ "action":"chop", "success":false, "error":"no_axe",
  "cost":{"ops":3,"ticks":40}, "context":{"has_axe":false,"near_log":true,"night":false} }
```
- 承重：`error` 必须是**枚举错误码**（`no_axe`/`standing_on_target`/`no_path`/`no_log`…），不是自由文本。

### L1 操作自我模型（元认知）
- 新组件 `src/self_model.rs`：累计 `action → {n_attempts, n_success, error_histogram, avg_cost}`。
- 派生 `deficiency = argmax(error_histogram)` 当 `success_rate < θ`。
- `alaya.self_list` 改为读这里的真实统计（「我会什么」→「我 chop 30% 成功率、卡在 no_axe」）。

### L2 RSI 提案 + 工具获取
- `rsi.rs` 从 deficiency 触发提案：`{trigger:deficiency(chop,no_axe), remedy:"craft_stone_axe", expected:"chop 成功率+70%"}`。
- `verifier` 客观门：执行补救后，**测量** chop 成功率是否真升（不是信任提案自述）。
- 通过 → 固化成「工具策略」`tool_policy: deficiency→remedy`（可遗传，见 L3）。

### L3 作用在脑的进化（Genome 扩展）
```rust
struct Genome {
  metabolism_decay_raw: f64,
  instinct_threshold_raw: f64,
  generative_order_raw: u8,        // 认知复杂度 1..8
  associative_learning_rate: f64,  // NEW 联想学习率
  consolidation_rate: f64,         // NEW 记忆巩固率
  utility_weights: [f64;11],       // NEW 11 动作效用权重（动作选择可进化）
  tool_policy: ToolPolicy,         // NEW 缺什么→补什么（可遗传）
}
```
- **认知阶收益腿**（修 `order` 退化的根）：`generative_order` 越高 → 对操作结果的预测模型越强 → 工具/运动规划越好。**当且仅当 L0 反馈通道打通、脑有操作数据可建模时，order 才有收益**（现在 order 是纯成本，因为没数据可建高阶模型）。
- 活体 `mind_server` 的 genome 从写死 `Genome::new(1.0,10.0)` 改为**在线 mutate + reproduce**，fitness 用真实 MC 后果。

### L4 运动原语优化（手和脚）
- 把 `placeBlueprintBlock` 站位、`hunt` 拉扯、pathfinder 目标选择等执行参数**参数化**，纳入同一个 self_model（`action=place_block, error=standing_on_target` → 学习「先站相邻格」）。
- 承重：motor 的改进必须来自**学到的参数**，不是改 JS 硬代码。

### L5 链接优化（记忆/联想塑形）
- 联想/巩固的**可塑性参数**（学习率、巩固率）进 Genome（L3），其「链接」（stimulus→action 倾向）由 L0 操作结果熏习（不是只学「刺激好坏」）。

## 3. 预注册杀线（客观数字门，做不到先换方法/诚实降级）

- **K1 通道闭合**：上线 30 分钟内 `self_model` 累计 ≥2000 条操作结果，≥90% 带非空 `success`。（证明操作结果真在流，不是空接口）
- **K2 元认知真**：移除斧子后，`self_list` ≤60 tick 内出现「chop 缺斧子」，且来自 `error_histogram.no_axe` 计数（非硬编码）；给回斧子后该条目消失。
- **K3 工具学会**：存在「缺斧子」时，RSI 提案「造斧子」→ verifier 通过 → 执行后 chop 成功率实测上升（≥+40% 且非硬编码）；否则 FAIL。
- **K4 脑进化**：G 代后真实 MC fitness 上升，且**消融对照**（只选代谢 vs 全脑参数）证明升幅主要来自脑参数（记忆率/效用权重/工具策略）而非仅代谢；脑参数遗传力≈0 判 FAIL。
- **K5 运动原语优化**：一个具体 motor 缺陷（如 place_block 站目标格失败）经学习参数下降，且修复**不是**写死在 her.js；否则 FAIL。
- **K6 自我升级加速**：连续代 fitness 上升速率或工具获取速率递增（每代学更快）；3 代平台期判 FAIL 或诚实降级「线性」。

## 4. 诚实分阶

- **v1（现在可做，闭合感知→操作回路）**：L0 + L1 + L2，杀线 K1/K2/K3。
- **v2（难，脑进化）**：L3 + L5，杀线 K4。
- **v3（前沿，可能合法 FAIL）**：L4 + L5 完整，杀线 K5/K6——这两条如果 FAIL 是诚实结果，不是 bug，标记「未达成」而非假装。

## 5. 与现有零件映射（续，不推翻）

| 新设计 | 已有零件 | 只差 |
|---|---|---|
| L0 反馈 | `cost_meter.rs`、`verifier.rs` | 接到每个动作结果 |
| L1 自我模型 | `alaya.rs self_list`、`associative.rs` | 读真实操作统计而非死刺激 |
| L2 RSI+工具 | `rsi.rs`（提案+被裁决，已降格） | 提案燃料=操作失败 |
| L3 脑进化 | `evolve.rs Genome/reproduce` | 活体 genome 可变异 + 扩脑参数 |
| L4 运动 | `her.js` 执行原语 | 参数化 + 进 self_model |
| L5 链接 | `associative.rs`、`consolidation.rs` | 可塑性参数进 Genome |
