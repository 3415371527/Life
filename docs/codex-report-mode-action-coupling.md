读完两边的实际代码（`src/minecraft_mind.rs`、`src/bin/mind_server.rs`、`minecraft/bot/her.js`），裁决如下。

**总体裁决**

方向必须下沉——`her.js` 的 `actionUtilities()` + `autoDecide()` 是 JS 侧的决策权威，明确违反「Rust 唯一权威」。但提案 1–3 与「关系」有硬伤，不能照原样落地：应先统一成 **FEP/身份定 goal → argmax 定具体动作**，并修掉词汇表/权重的自相矛盾。

- **命题本身：PASS** —— 「Rust 唯一权威」确实要求决策模式与行动词汇表只在 Rust，`her.js` 里的 `score:` argmax 是明确违规；但更该做的是先合并新旧两条决策路径，而不是新增第三条平级路径。
- **设计1 `McAction`：FAIL** —— 枚举 11 个与 argmax 9 个不对齐：`Eat`/`Drink` 被并进一个不在枚举里的 `survival`，而 `Fight`/`Flee` 的区分阈值（`health>10` 那条）没写进 Rust，必然产生死变体。
- **设计2 env flags：FAIL** —— `has_threat` 与已有 `threat_distance` 冗余（Rust 直接 `is_some()` 即可），`has_drops`/`has_farm` 在给定分式里根本不被消费（`collect`/`farm` 都是无条件分），只有 `has_log` 真正生效。
- **设计3 `utility_decide`：FAIL** —— `collect=0.5` 无门控，在昼/夜都压过 `rest(0.35)/explore(0.1)/chop(0.4)/farm(0.3)/shear(0.25)/milk(0.25)`，argmax 退化成 `fight/survival/collect` 三选一，6/9 个动作永不可达。
- **设计4 `Response.action`：PASS** —— 加字段的机制可行；但同一 `Response` 同时带 `goal` 与 `action` 会制造双权威，必须定义优先级并同步 `default_response()` 与所有构造点。
- **设计5 `her.js` 重接：PASS** —— 边界正确（身体算 flag、Rust 出 action、Node 只执行原语）；但若 Rust 只回 `Survive`，Node 的 `autoSurvive()` 里 eat/drink/cold 分支仍残留决策，会架空「行动词汇表唯一权威」。
- **关系（argmax vs `decide_oriented`）：FAIL（若按提案平级并存）** —— 正确解是 argmax 作为 FEP 的下游：`decide_oriented` 先定 goal（flee/eat/explore/rest，含身份联想覆盖），再在该 goal 内用效用 + env flag 选具体 `McAction`；替换会丢掉情绪/身份层，平级并存会保留两个 Rust 决策源。

**建议改法（一句话版）**：把 `McAction` 收敛到 argmax 实际可选的集合（含 `Survive` 而非 `Eat`/`Drink`，或让 Rust 直接输出 eat/drink），`collect` 用 `has_drops` 门控、`farm` 用 `has_farm` 门控，`decide_oriented` 的输出作为 `utility_decide` 的输入做 goal 内动作分解，`her.js` 删掉 `actionUtilities` 后统一走一条 `Observation → Response{goal,action}` 的决策链路。