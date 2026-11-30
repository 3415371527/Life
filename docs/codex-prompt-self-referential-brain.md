你是对抗评审（第二路）。不放水。逐条结论，末行 `VERDICT=PASS/FAIL`。

# 背景

上一稿「具身自我改进回路」你判 FAIL，三条硬纠正：①反馈信号用 context 不用 error 枚举；②「学会用工具」=检索+评分(bandit)不是查表；③单个体在线 mutate+reproduce=假进化（`reproduce`=self 替换随机游走），真进化要**种群或可重置评估**。本稿是据此重写的新架构。

# 本稿：自指可进化脑（全文在 `docs/architecture-self-referential-brain.md`，要点如下）

**前置硬约束**：种群+可重置评估。主机制选**快照回滚 (1+λ)-ES**：拷贝 MC server world 目录+bot 状态作快照 W → 在 W 上跑一个突变体 T tick 记 fitness → 回滚 W → 跑下一个；同一起点比 λ 个突变体。

**Genome**（可演化表示）：
```rust
struct Genome {
  cppn: Cppn,              // 间接编码：CPPN 生成 brain_config（耦合权重/11动作效用权重/工具槽）
  generative_order: u8,    // 认知阶 1..8
  associative_rate: f64, consolidation_rate: f64,
  mutation_rate: f64,      // 自身变异率（二阶元参数）
  meta_mutation_rate: f64, // 变异率的变异率（三阶，Coward 2024）
  selection_pressure: f64, exploration_temp: f64,
  policy: PolicyAst,       // 动作策略程序 = GP 树（受限 DSL）
}
```
**受限 DSL**（policy）：`Action(McAction) | Bandit(tool_slot) | If(Cond,..,..) | Seq | Repeat`；Cond=`Has(tool)|Near(res)|Night|Hungry(θ)|Error(签名)`。`Bandit(tool_slot)` 从 `minecraft-data.recipesFor`+动作 schema 生成候选 remedy，按 `E[Δsuccess]`（带不确定性后验）排序选——不是查表。

**Fitness**（真实 MC）：`{survival_ticks, tasks_completed, resources, tools_acquired}` 加权。

**RSI 提案**：脑评估期间从操作结果累积 `self_model`（动作→成功/错误直方图）→ 读 deficiency「chop 30%、signature=no_axe」→ 提案改 genome（cppn/policy 子树/meta_param/加 tool_slot）→ verifier 客观门（下一快照评估测 fitness 是否真升）→ 通过才可遗传。

**杀线**：K1 评估可重置(同 genome 同快照跑两次方差<1%)；K2 选择压真实(升幅>随机游走对照)；K3 元进化真实(mutation_rate 收敛到非初始值、遗传力>0.3)；K4 结构进化真实(CPPN 结构变化归因>权重噪声)；K5 RSI 有效(缺工具→提案→工具率+40% 且非硬编码)；K6 加速(连续代 fitness 升速递增，3 代平台判 FAIL/降级)。

# 请逐条裁决

1. **快照回滚 (1+λ)-ES 在 mineflayer+vanilla MC 上能不能真落地**？world 目录拷贝/恢复会不会有状态泄漏（实体 tick、区块保存、bot 重连竞态、随机数种子）？还是「可重置评估」在 MC 上根本做不到、只能并行种群？这是 K1 的承重。
2. **CPPN 间接编码生成 brain_config**，对一个「FEP 模块脑」而不是大神经网络，是不是又在假装「进化结构」？CPPN 变异会不会退化成权重噪声（K4 消融能否真区分「结构归因」vs「权重归因」）？还是说对一个 11 权重+几参数的小配置，CPPN 是杀鸡用牛刀、直接变异更诚实？
3. **「进化进化参数」(meta_mutation_rate 三阶)** 会不会像 Clune 2008 那样在崎岖地形上失灵——元参数自己进化出「低于最优」甚至发散？K3「遗传力>0.3」这个数字在 (1+λ)-ES 单系谱下**能不能估**（遗传力需要多系谱/种群）？K3 是不是又是伪命题？
4. **受限 DSL + GP 进化的 `policy`** 是不是「进化方法」的诚实形态，还是又太受限（几行 AST 能表达的比 `utility_decide` 死表强多少）？`Bandit(tool_slot)` 的检索+评分是否真能「学会用工具」而非「把查表藏进工具槽」？
5. **RSI 提案「改 genome 自身」** 在 L1–L2 下，verifier 客观门 + 快照评估，是不是真「脑设计自身」，还是又变成「提案→人肉调参」的变体？提案空间（改 cppn/policy/meta_param）是不是可控的（不会提案出有害自改）？
6. 六条杀线里，**最薄的承重线是哪条**？是不是还是 K1（可重置评估）——K1 不过，K2~K6 全无意义？如果 K1 在 MC 上做不到，本稿是不是从根上就该改成「并行种群」而不是快照回滚？

VERDICT=PASS/FAIL
