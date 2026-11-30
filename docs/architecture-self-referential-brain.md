# 自指可进化脑（Self-Referential Evolvable Brain）——完整设计稿

> 目标：让 AYANE 的脑通过真实操作反馈**持续设计自身**——进化自己的进化参数（元进化）、
> 进化自己的结构（间接编码）与动作策略程序（受限 DSL），并用 RSI 提案 + 客观门裁决。
> 诚实定位：钉在 **L2–L3**（策略自主 + 部分元改进），**不是 L5**（任意自改代码，被 Rice/Gödel/Löb 卡住）。

## 0. 前置硬约束（不满足则整稿作废）

**种群 + 可重置评估。** 单个体在线 mutate+reproduce = 假进化（codex 已裁决，`reproduce`=self 替换随机游走）。

本稿主机制选 **快照回滚 (1+λ)-ES**：
- 世界快照 W（拷贝 server world 目录 + bot 状态）→ 在 W 上跑一个突变体 T tick → 记 fitness → 回滚到 W → 跑下一个。
- 同一初始状态下比 λ 个突变体，fitness 可比；「代」才是真代。
- 备选：并行种群（N 个 bot 同跑 μ,λ），资源重，但能同时做 novelty/QD。

## 1. 总循环

```
种子 genome G
循环:
  1. 快照世界 W
  2. 评估 F(G) = 在 W 上跑 G 的脑 T tick，记 {存活,任务,资源,工具}
  3. 生成 λ 个突变体 G'_1..G'_λ（变异结构/参数/元参数/策略程序）
  4. 每个 G'_i：回滚到 W，跑 T tick，记 F(G'_i)
  5. 选择：G ← argmax F(G'_i) 若 F(G'_i) > F(G)   // (1+λ)-ES
  6. RSI 提案：脑的 self_model 读操作结果 → 提案改 G → verifier 客观门 → 通过则作为额外突变种子
  7. 下一代
```

## 2. 基因组 schema（可演化表示 = 进化代码/结构的诚实形态）

```rust
struct Genome {
    // 结构基因：一个 CPPN（间接编码）生成脑的配置，变异 CPPN → 结构相干变化（非随机权重噪声）
    cppn: Cppn,                          // {node_genes, conn_genes} → brain_config
    // 认知/记忆参数（直接编码，可变异）
    generative_order: u8,                // 认知阶 1..8
    associative_rate: f64,               // 联想学习率
    consolidation_rate: f64,             // 记忆巩固率
    // 元参数（自指进化：进化参数本身是基因，二阶/三阶）
    mutation_rate: f64,                  // 自身变异率（二阶）
    meta_mutation_rate: f64,             // 变异率的变异率（三阶，Coward 2024）
    selection_pressure: f64,             // 选择压
    exploration_temp: f64,               // bandit 探索温度
    // 动作策略程序：GP 树（受限 DSL，不是任意代码）
    policy: PolicyAst,
}

// CPPN 生成的 brain_config：
struct BrainConfig {
    coupling_weights: [f64; N],          // soma↔mind↔alaya 耦合
    utility_weights: [f64; 11],          // 11 动作效用权重（动作选择可进化）
    tool_slots: Vec<ToolSlot>,           // 工具槽：deficiency→候选 remedy 检索器（非查表）
}
```

### 受限 DSL（`policy` 的语法，GP 进化树）

```
PolicyAst ::=
    | Action(McAction)                  // 选固定动作
    | Bandit(tool_slot)                 // 从工具槽检索候选 remedy，bandit 按 E[Δsuccess] 选
    | If(Cond, PolicyAst, PolicyAst)
    | Seq(PolicyAst, PolicyAst)
    | Repeat(PolicyAst, n)
Cond ::= Has(tool) | Near(resource) | Night | Hungry(θ) | Error(签名) | Always
```

关键：`policy` 是**检索+评分**（`Bandit(tool_slot)` 从 `minecraft-data.recipesFor` + 动作 schema 生成候选、按带不确定性的后验排序），不是 `deficiency→remedy` 查表（上一稿 codex 已否掉查表）。

## 3. Fitness schema（真实 MC 后果，非模拟）

```rust
struct Fitness {
    survival_ticks: u64,      // 存活 tick
    tasks_completed: u64,     // 完成的任务（建房/收集/合成/工具）
    resources: f64,           // 资源效率（每 tick 净资源增量）
    tools_acquired: u64,      // 工具获取数（斧/镐/炉/床…）
}
// F = w1·survival + w2·tasks + w3·resources + w4·tools（权重预注册，消融时逐项去掉）
```

## 4. 评估机制（快照回滚）

```
评估(genome G, 世界 W, T):
  1. 保存快照 W（copy server world 目录；bot 重置到固定出生点+固定背包）
  2. 用 G 构造脑（CPPN→brain_config + policy AST 解释执行）
  3. 跑 T tick（脑驱动 her.js 动作，操作结果回传 self_model）
  4. 记 fitness
  5. 回滚：恢复 world 目录、kill bot
  6. 返回 fitness
```

## 5. 自我模型 + RSI 提案 schema（脑设计自身的落点）

```rust
// 脑在评估期间从操作结果累积（L0 通道，上一稿的 context 版信号）
struct SelfModel {
    action_stats: HashMap<Action, Stat>,   // Stat = {n_attempts, n_success, err_hist, avg_cost}
    deficiencies: Vec<Deficiency>,         // Deficiency = {action, signature, rate}
}

// RSI 提案：脑读 deficiency → 提案改自己的 genome，客观门裁决后才可遗传
struct RsiProposal {
    trigger: Deficiency,                   // "chop 成功率 30%，signature=no_axe"
    target: ProposalTarget,                // 改 cppn / policy 子树 / meta_param / 加 tool_slot
    payload: ChangeSpec,                   // 具体改法（如 "policy 根插 Bandit(tool_slot_axe)"）
}
// verifier 门：执行 payload 后，在下一个快照评估上客观测 fitness 是否真升（不是信提案自述）
```

## 6. 每层承重杀线（预注册，客观数字门）

- **K1 评估可重置**：同 genome 在「同一快照 W」跑两次，fitness 方差 < ε（ε=1%）。杀线：回滚不干净（状态泄漏）判 FAIL——这是全部后续的前提。
- **K2 选择压真实**：G 代后种群平均 fitness 上升，且升幅 > 同种子「纯随机游走」对照（(1+λ) 但变异后随机选，不按 fitness 选）。杀线：fitness 不升或升幅=噪声。
- **K3 元进化真实（进化进化参数）**：`mutation_rate`/`meta_mutation_rate` 在 G 代后**收敛到非初始值**，且遗传力显著（元参数与 fitness 相关）。杀线：元参数无选择响应（遗传力≈0）判 FAIL。
- **K4 结构进化真实（进化代码）**：CPPN 生成的结构（耦合/效用权重/拓扑）在 G 代后发生**可归因变化**（非纯权重噪声；消融：只变异权重 vs 变异 CPPN 结构，前者不升后者升）。杀线：结构不变或变化=噪声。
- **K5 RSI 提案有效（脑设计自身）**：self_model 读到「缺工具 X」→ 提案「加 tool_slot / 改 policy」→ verifier 门通过 → 工具获取率实测上升（≥+40% 且非硬编码）。杀线：提案是查表或执行后 fitness 不升。
- **K6 非玩具（自我升级加速）**：连续代 fitness 上升速率递增（每代学更快）或工具获取速率递增；3 代平台期判 FAIL 或诚实降级「线性」。

## 7. 预注册验证门（数字，做不到先换方法）

| 门 | 数字 | 不过→ |
|---|---|---|
| G1 可重置 | K1 方差<1% | 换并行种群（放弃快照） |
| G2 选择压 | K2 升幅>噪声 | 换 novelty/QD（纯 fitness 卡局部最优） |
| G3 元进化 | K3 遗传力>0.3 | 诚实降级：元参数不进化，改手调 |
| G4 结构进化 | K4 结构归因>权重归因 | 降级：只进化参数不进化结构 |
| G5 RSI | K5 工具率+40% | 降级：工具策略手写，RSI 只提案不自动改 genome |
| G6 加速 | K6 递增 | 诚实降级「线性」（非超线性也报告） |

## 8. 诚实分阶

- **v1（可重置评估 + 种群选择）**：K1/K2，先证明「真选择压」存在——这是 0→1。
- **v2（元进化 + 结构进化）**：K3/K4，进化参数 + CPPN 结构——这是你要的「进化进化参数 + 进化代码」。
- **v3（RSI 脑设计自身）**：K5/K6，脑读操作结果 → 提案改自身 → 客观门——L2–L3 形态。

## 9. 文献映射（这不是拍脑袋，是有论文的地基）

| 本稿 | 文献 |
|---|---|
| 元进化（进化进化参数） | Coward et al. 2024 ICML《Higher Order and Self-Referential Evolution》；Bedau & Packard 2003 |
| 结构进化（间接编码） | Miikkulainen《Open-ended Neuroevolution》（GRN/HyperNEAT/CPPN） |
| 逃局部最优 | Novelty Search（Lehman & Stanley）；MAP-Elites / QD |
| RSI 脑设计自身（L1–L2） | IBM/CACM RSI 现状（compression not frontier）；L1–L5 框架 |
| 崎岖地形元进化会失灵（诚实警告） | Clune et al. 2008《Natural Selection Fails to Optimize Mutation Rates》 |
