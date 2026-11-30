裁决先给：**不是真耦合，是「语义对齐 + 运行时复制」；对「D 步真耦合」这一宣称，FAIL。**

下面逐条给杀线，全部对代码核实过。

## Q1 真耦合还是语义对齐+运行时复制？

结论：**语义对齐 + 运行时复制，不是真耦合。**

承重杀线只有一条，看依赖和数据流：[Cargo.toml](D:/game/game/Life/Cargo.toml) 里 `life` 只依赖 `serde_json` 等，**没有 `probe` 依赖，没有 build.rs，没有任何代码生成**。world 测试里的契约是一段手工贴进去的字符串常量（[craft_runtime.rs](D:/game/game/Life/src/craft_runtime.rs:480)），不是 probe `emit_contract` 的实时输出。

执行路径 [tech_prereqs_met](D:/game/game/Life/src/minecraft_mind.rs:415) 调的是 `craft_met`（内部硬编码 `craft_expr()`）和 `gating_met`（内部硬编码 `gating_expr()`），**从不调 `craft_met_from_contract` / `load_contract`**。也就是说「probe 提取出来的算子被 world 求值」这件事，在运行时一次都没发生过。

诚实的分界线：真耦合 = world 的执行路径消费的是 probe 产出的工件——要么运行期加载 `emit_contract` 的 JSON，要么构建期从 probe 输出生成/校验一个签入文件，probe 改动会传导到 world。现在 world 里那套 `fold/and/or/has/ge/tier/has_one` 求值器（[craft_runtime.rs](D:/game/game/Life/src/craft_runtime.rs:60)）和 probe 的 `eval_typed`（[dsl.rs](D:/game/game/Life/eval/probe/src/dsl.rs:161)）是**两份人手维护的平行实现**，契约路径只存在于 `#[cfg(test)]`，还只喂冻结快照。

你说的「耦合价值是不是只在机制本身」——对，而且这个机制现在还没接通。craft/gating 的 world 接线本质确实是「手写 for/层级比较 → 另一份手写 DSL 求值」的 refactor，不是新能力；唯一的增量价值（probe 算子→world 求值）因为数据流断了而为零。

## Q2 测试强度够吗？

结论：**不够，够不上「测耦合」。**

golden JSON 是静态快照，这是实打实的洞：probe 的 `expr_to_json`、`CONTRACT_VERSION`、body 结构、op 名字随便改，world 测试照绿，因为那个字符串已经冻在测试里了。没有任何 live 的 probe emit → world load 往返。

两个已暴露的守卫 bug 我确认了，而且**同类洞还在**：

- `is_semantic_null` 的结构化背包域只放了 `{stone:3, iron_ore:1}` 两个物品名（[compress.rs](D:/game/game/Life/eval/probe/src/compress.rs:225)），Str 域只有 `stone/iron_ore/wooden_pickaxe/stone_pickaxe`。真实世界的 `raw_iron`、`coal`、`cobblestone` 都不在域里——对 `smelt(item="raw_iron")` 这种真实算子，`has_one` 在整个探针网格上恒 0，照样会被误判常数杀掉。守卫只是碰巧把「stone/iron_ore」同时放进了背包域和 Str 域，才让当前 smelt 测试活下来，不是覆盖了真实语义。
- 更阴的一个：craft 能活过守卫，**不是因为它被证明非 null**，而是 recipe 域里塞了 `[0]`、`[1,1,0]` 这种 `List[Int]`，`has(inv, req)` 里 `req[0]` 要 Str 就报错；守卫把 Err 当「非 null」放行（[compress.rs](D:/game/game/Life/eval/probe/src/compress.rs:264) 的 `all(|o| o.is_some())` 为假→不判 null）。所以守卫对 craft/smelt 的「验证」是空的，是类型错位救了它。
- 1024 上限（[compress.rs](D:/game/game/Life/eval/probe/src/compress.rs:265)）只是把 64 放大到刚好装下 smelt 的 320，仍是**带损截断**：≥5 参数、域再大一点的算子照样被截，而且截断不报警。

补到「够」至少要：live 交叉 crate 往返（probe `emit_contract` → world `load_contract` → 与直连路径断言一致，覆盖 craft/gating/smelt 三族）；对抗/负对照（改版本、改 body、换 op、换物品名，断言 world 显式失败或结果变化）；把守卫域对齐真实物品词汇表，并把「Err=放行」改成显式「无法判定」，截断改成大声失败。

## Q3 再挖 bug

逐条：

1. **craft 精确名 vs count_item 木材族归一，确认潜伏分歧。** `craft_met` 的 `has` 精确匹配（[craft_runtime.rs](D:/game/game/Life/src/craft_runtime.rs:115) 附近），`count_item` 按 `_log`/`_planks` 族求和（[game_knowledge.rs](D:/game/game/Life/src/game_knowledge.rs:244)）。当前阶梯 oak-only 没爆，但同一物品两条路径会给出相反答案，一旦出 birch 就炸。
2. **tier 映射是 4 份，会漂移，而且已经有死代码。** `pickaxe_gate_block`（craft_runtime.rs:348）+ `craft_runtime::tier_of`（:52）+ probe `dsl::tier_of`（dsl.rs:147）+ `game_knowledge::pickaxe_tier/tier_of`（game_knowledge.rs:218/229）。`game_knowledge` 那套 tier 函数现在执行路径已经不走（gating 改走 craft_runtime），是死代码；但 live 的 `craft_runtime::tier_of` 和 probe `dsl::tier_of` 两份**必须逐字一致，却没有任何测试强制一致**。
3. **smelt 是「没耦合」，不是「诚实不硬接」——但被列进已耦合是误报。** world cp10 走 `needs_any=[iron_ore,raw_iron]` 的 OR + `needs_furnace` + `needs_fuel` flag，根本不调 `smelt_met`；probe smelt 是单 item 的 `and(has_one(item), furnace, fuel)`。两者连谓词都不是同一个。`smelt_met` 在生产路径零调用，纯摆设。
4. **「耦合失败以耦合失败显现」在执行路径不成立。** `craft_met`/`gating_met`/`smelt_met` 都是 `Err→false`（吞错），只有没人用的契约路径会显式抛 `ContractError`。执行路径遇错静默变 false。
5. **gating_met 收工具不看数量>0**（[craft_runtime.rs](D:/game/game/Life/src/craft_runtime.rs:408) 从 `inv.keys()` 收集），零计数的镐条目也会被当成有镐。小，但属于同一类不严谨。

## Q4 三条件闭环没？下一步修什么？

- 条件①（库函数在世界脑执行路径可被调用）：**没闭环。** 执行路径是硬编码重实现，不是 probe 产出的库；smelt 连硬编码 DSL 都没接。
- 条件②（世界子问题在 DSL 内可表达）：craft/gating 闭环，smelt 半闭环（单 item 对不上 OR 两 item）。
- 条件③（probe 与测量分离 + 干净契约 + 失败显式）：**半闭环。** 分离成立，契约版本/op 校验存在，但只对冻结 golden 生效，不在执行路径；执行路径还吞错。

**「真耦合」不配，FAIL。**

按承重排序修：

1. **让执行路径真的消费 probe 产出的契约**——构建期从 `emit_contract` 生成并校验签入文件（或运行期加载），把 `tech_prereqs_met` 的 craft/gating 改成走 `load_contract` 后的算子。这是唯一让「耦合」从假变真的改动，其余都是外围。
2. **live cross-crate 往返测试 + 对抗负对照**，覆盖 craft/gating/smelt 三族。
3. **消灭重复映射**：tier_of / 物品族归一单源化，至少加跨 crate 一致性测试。
4. **修 semantic-null 守卫**：域对齐真实物品词表、Err 不再当「非 null」放行、截断大声失败。
5. **smelt 要么接 DSL 要么明确 descope**，别写进已耦合清单。
6. **执行路径 eval 错误显式上抛**，别吞 false。

VERDICT=FAIL