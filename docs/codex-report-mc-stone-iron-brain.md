**逐条结论 + 承重杀线**

**Q1 脑进化口径 — FAIL**
- 「脑沿确定性阶梯攀升」不能对外称「脑进化」，这是把静态数据注入说成认知演进；你方案里的诚实口径本身对，但标题/验收若仍用「脑进化」就是误导。
- 更贴「最高上限且诚实」的定位：**确定性工具链的脑内化 + 第七识自我清单（能力元认知：我有什么/缺什么/下一步造什么）**，并显式声明「预注册、非涌现」。
- 杀线：`README`/`PREREGISTRATION.md`/提交信息出现「自发发现冶金」「涌现式学会」「无预注册配方」→ FAIL；`self_list` 不是由 Rust 侧 `TechStep/next_tech_step` 客观状态导出、仍由 JS 镜像装饰 → FAIL。

**Q2 分层 — PASS（带边界）**
- `TechStep`/配方数量/材质门控放 `game_knowledge.rs`，`next_tech_step(obs)` 放 `minecraft_mind.rs` 是对的：前者是纯常识表，后者才懂 `Observation`。
- 独立 `src/tech.rs` 非必须，现在拆是过度工程。
- 杀线：`game_knowledge.rs` 依赖 `Observation`/`serde_json` → FAIL；`minecraft_mind.rs` 里硬编码 `8/3/2` 配方数或「wooden→stone 镐门控」魔法数 → FAIL。

**Q3 完整 cp2–cp10 — 方向 PASS，实现 FAIL**
- 「cp6+ 是假起点」成立；但你的「完整」仍缺根节点 `cp1_log`。从空背包开始，`next_tech_step` 会返回 `None`，攀爬依赖 rest-goal 的环境性 `Chop`，不是脑驱动技术链。
- 应为 **cp1–cp10**：`cp1_log = Chop/Collect oak_log`。
- 杀线：空背包下 `next_tech_step` 返回 `None`（没有首个可执行技术动作）→ FAIL；`cp4_table/cp7_furnace` 只以背包物品为 goal、不校验「已放置方块」→ FAIL。

**Q4 craftAndPlace 自动放置 — FAIL**
- 自动放置是决策泄漏：放置改变世界状态、有战略后果，必须由脑显式决定。
- 建议新增 `Place` 动作（或 `Craft` 响应带脑设定的 `place=true`），由 Rust 输出，身体只执行。
- 杀线：`her.js` 按产物名自动 place 而无 Rust 指令 → FAIL；没有 `Place` 且没有多帧 `tech_plan` 机制 → FAIL（cp4/cp7 无法闭环，因为合成和放置是两帧）。

**Q5 raw inventory — 方向 PASS，所列 flag FAIL**
- raw `HashMap<String,u32>` 比预烘焙 bool 上限高、更诚实；坑是木种归一化（`oak_planks` vs `birch_planks`）和必须带数量，serde/隐私不是问题。
- 但 `has_pickaxe`/`has_stone_pickaxe`/`has_fuel` 由身体计算就是知识泄漏，违反你自己「配方知识留 Rust」的原则，必须由 Rust 从 raw inventory 推导。
- 身体只留真正需要世界扫描的：`has_stone`、`has_iron_ore`（附近方块）、`has_crafting_table`、`has_furnace`（已放置方块）。
- 杀线：`Observation`/JS 输出 `has_pickaxe`/`has_stone_pickaxe`/`has_fuel`（身体烘焙语义）→ FAIL；JS 镜像仍作为配方真相源 → FAIL。

**Q6 MC 事实 — FAIL**
- **熔炉是 3×3 工作台配方（8 圆石），不是 2×2**；你的 `cp7_furnace` 漏了 `needs_table=true`。现有 `her.js:1846` 的 `craftFurnace` 用 `null` 表合成，需要改到工作台。
- 其余基本对：木镐挖石、石镐挖铁、无镐不掉石、石镐=3圆石+2棍需工作台、木镐=3木板+2棍需工作台、铁矿石熔炼需任意燃料（煤/木炭/原木/木板都行）。
- 补正：1.20.1 挖 `iron_ore` 方块掉 `raw_iron`，cp9 目标应是 `raw_iron`；cp10 的 `(iron_ore|raw_iron)` 是 OR 前置，你的 `needs_items` 只有 AND，需扩展前置表达。
- 杀线：cp7 无 `needs_table` 或按 2×2 实现 → FAIL；cp9/cp10 只认 `iron_ore` 物品、忽略 `raw_iron` → FAIL；`has_stone/has_iron_ore` 只扫 y-1..4/20，无暴露石铁时链死 → K3 必须保证暴露石铁。

**Q7 K1–K3 — K1 PASS，K2 PASS，K3 FAIL**
- K1：承重可证伪，但需补三样：根 `cp1_log`、cp7 的 `needs_table`、cp10 的 OR 前置；再加「goal_item 已达成则不再重复该 step」。
- K2：承重可证伪；补负对照「有 furnace/stone 但 goal=flee/eat 时不出 Mine/Craft/Smelt」。
- K3：**现写法会被短路**。`eval/curriculum.js:5` 的 `CHECKPOINTS` 只 `hasItem`，无法区分铁锭来自脑挖掘、宝箱还是铁傀儡；「世界有铁」不是可证伪杀线。
- K3 收紧为：跑 `mind_server + her.js`（不是 `climb_agent.js` 脚本）；固定 seed/world、`generate-structures=false`（无村庄/铁傀儡/宝箱）或清空箱子；用服务端 `stats/<uuid>.json` 的 `minecraft:mined`/`minecraft:crafted`/熔炼统计断言因果链；明确阈值（cp1–cp7 硬过，cp8–cp10 仅当世界含可控铁脉时过）；保持 tile drops 开启（否则石头/铁矿不掉）。
- 杀线：`iron_ingot` 可由非脑挖掘路径进入背包 → K3 作废；K3 未跑 `mind_server+her.js` → 不算「脑驱动」。

整体方向对，但 Q1 措辞、Q3 缺根、Q4 自动放置、Q5 身体烘焙工具 flag、Q6 熔炉门控、Q7 短路这六处任一处不修都会让方案在评审中倒下。按当前文本不放水。

VERDICT=FAIL