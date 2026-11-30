你是对抗评审（第二路）。不放水。逐条结论，末行 `VERDICT=PASS/FAIL`。大白话，给承重杀线，别用术语糊弄。

# 背景（已确立，不用重审）

cyber-life 的「两个测试项目」耦合 = 世界层（`eval/` MC）+ 任务层（`eval/probe` 纯函数探针）+ 桥。codex `option-a-review` 定义 D 步「真耦合」三条件：①库函数在世界脑执行路径可被调用 ②世界子问题在 DSL 内可表达 ③probe 与世界测量分离、干净接口契约，耦合失败以「耦合失败」显现。

已落地：
- **probe**（`eval/probe`，纯 Rust 零依赖）：3 骨架×30 实例 + MDL 打分器 + alias/semantic-null 守卫 + BUE + craft/gating/smelt 三族。28 绿 + 1 ignored。
- **world**（life crate）：`craft_runtime.rs`（最小求值器 fold/and/or/has/tier/ge/has_one + craft/gating/smelt 算子 + 契约 load_contract/decode_expr/ContractError）+ `minecraft_mind::tech_prereqs_met` 的 craft AND 检查与 gating 门控改用 DSL 求值。251 绿。
- **契约**：probe `emit_contract`（版本化 JSON + 结构化 body）↔ world `load_contract`（serde_json 解码 + op 校验）。

# 关键代码（执行路径 vs 契约路径的分叉）

`minecraft_mind::tech_prereqs_met` 当前：
```rust
if !crate::craft_runtime::craft_met(inv, step.needs_items) { return false; }   // 内部硬编码 craft_expr()
if !step.needs_any.is_empty() && !step.needs_any.iter().any(|n| count_item(inv, n) >= 1) { return false; }
if !crate::craft_runtime::gating_met(inv, step.needs_pickaxe) { return false; } // 内部硬编码 gating_expr()
// ... needs_furnace / needs_fuel / needs_near_block 仍是 flag
```

`craft_runtime` 里有两套：
- `craft_met(inv, recipe)` → 求值硬编码的 `craft_expr()`（fold/and/has）。
- `craft_met_from_contract(inv, recipe, json)` → `load_contract(json)` 解码 → 求值。**只有测试用，`tech_prereqs_met` 不调它。**

契约往返测试是「golden JSON」：从 probe `emit_contract` 抓一次、硬编码成 world 测试里的字符串常量，不是 live 的 probe emit → world load。

# 四个问题（逐条裁决）

**Q1 真耦合吗，还是「语义对齐但运行时复制」？**
- 执行路径调 `craft_met`（硬编码 `craft_expr()`），不调 `craft_met_from_contract`（契约加载的算子）。契约往返是离线验证，不喂执行路径。
- 这是「真耦合」还是「弱耦合」？诚实分界线是什么？
- 进一步：craft/gating 的 world 接线本质是「for 循环 / 层级比较 → DSL 求值」的 refactor，不是新能力。「耦合」的价值到底在哪——是不是只在「契约允许 probe 提取的算子被 world 求值」这个机制本身？

**Q2 测试强度够吗，会不会因强度不够胜任不了「测耦合」？**
- golden JSON 是静态快照，probe `emit_contract` 改了不会自动让 world 测试失效。这是不是洞？
- 本轮守卫暴露两个 bug：①is_semantic_null 的 List 探针域只有 List[Int]，has/has_one 在结构化背包上恒 0 被误判常数 ②64 上限把 smelt 4 参数 320 组合的靠后参数非零值截掉、恒 0 误判常数。说明守卫测试强度对扩域后的 DSL 不够。还有没有同类「有限探针扩域后失效」的洞？
- 补什么测试才算够？负对照/对抗/live 交叉 crate round-trip/…？

**Q3 有 bug 吗（再挖我没看到的）？**
- `craft_met` 的 `has` 精确名匹配 vs `game_knowledge::count_item` 木材族归一（_log/_planks），当前 oak-only 没爆但语义分歧潜伏。
- gating 的 `pickaxe_gate_block` 硬编码映射（"wooden"→"stone"、"stone"→"iron_ore"、"iron"→"diamond_ore"）与 `game_knowledge::tier_of` 的 Int 层级是两份独立映射，会漂移。
- smelt 的 world 检查（needs_any OR + furnace/fuel flag）没接 DSL（probe smelt 是单 item，world 是 OR 两 item）。这是「没耦合」还是「诚实不硬接」？
- 再从「真耦合 / 测试强度 / bug」三个角度挖。

**Q4 综合**：D 步三条件各自到底闭没闭环？「真耦合」这个宣称现在配不配？下一步修什么（按承重排序）？

末行 `VERDICT=PASS/FAIL`（对「D 步真耦合」这一宣称裁决）。
