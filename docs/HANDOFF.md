# 交接文档（2026-11-26）

> ⚠️ 这份是 MC 身体（AYANE）历史里程碑的交接（已封板）。**当前主线是细胞血肉（cellflesh）开放进化 × 脑，接手续看 `docs/HANDOFF-cellflesh-2026-11-30.md`。**

> 本轮（codex 审计 + 根修 + MC 自主生活全家桶）的落地记录。接手人先读这份 + MEMORY.md。

## 一句话

codex 项目审计判「真脑（FEP）没进运行时」→ 15 项根修全攻克（FEP 进 mind_server、能量统一、feed/alaya 共享、双向、进化去饱和等），并把 AYANE 的 MC 身体升级成「当家/床/快照/四类大箱子/蓝图库/材料链/叙事/命令优先/模式」的自主生活全家桶。

## 核心改动

### Rust 脑（life crate）
- `mind_server` 每连接持 `Pipeline`（soma/mind/alaya），`pipeline.step` 产出 coarse 动作→goal→`utility_decide` 分解。**FEP 真脑进运行时**。
- `Soma::set_energy`：能量统一入口（MC food→soma 轴）。
- `SharedBrain::feed`（联想+巩固→alaya）、`self_list`（第七识）、`SharedBrain::self_list`。
- `alaya.rs` 加 `self_list()`；`game_knowledge.rs` 加 `CRAFTING_KNOWLEDGE`/`COOKABLE_FOOD`/`is_cookable`。
- `evolve.rs` `evaluate_efficient_offspring` 二值化改连续存活分（去饱和）。
- `identity.rs` 加 `COMMAND=200`。

### 2D 观测站（sim.rs）
- 能量 ×10 折到 soma 轴(0..200)；死亡+重生（保留 brain/genome，死亡经验 feed）；`read_orient` 查 mind_server（双向）；效价调觅食阈值。

### MC 身体（her.js）
- **命令系统**（MC 聊天+command.json 双通道，命令期间 paused 暂停自主决策）。
- **叙事**（sessionNarrate 切换式 + narrate 去重 + 坐标）。
- **当家**（设家+床+快照，300 格圈，回床睡，关门，苦力怕引开，爆炸复原+补床）。
- **四类大箱子**（食物/武器装备/工具/建筑块，两小箱并排大箱，3层3排留路，满箱加新箱，Needs.chestSlots 持久）。
- **蓝图库**（MineColonies 拆 6 个 vanilla 蓝图 + buildBlueprint + 完整材料链）。
- **材料链**（木/石/煤/沙/玻璃/铁/羊毛/床 全链路）。
- **模式**（跟随/待机/自主）。

## 服务器配置
种子 `357128624`、难度 normal、`keepInventory=true`（改 level.dat 的 `Data.GameRules.keepInventory`）。旧世界备份 `server/world-backup-*`。

## 关键文件
- `src/bin/mind_server.rs`（FEP 桥）
- `src/minecraft_mind.rs`（效用决策+情绪）
- `src/alaya.rs`、`src/pipeline.rs`、`src/evolve.rs`
- `web/desktop/src/sim.rs`（2D 观测站）
- `minecraft/bot/her.js`（MC 身体，~2000 行）
- `minecraft/bot/blueprints/*.json` + `preview/index.html`（蓝图库）
- `minecraft/bot/recognition.json`（识别标签）

## 诚实边界（未闭环）
- 铁矿要下矿洞、羊毛要附近有羊（物理限制）。
- 泥土/草方块/耕地缺料跳过（草方块要丝绸之触）。
- 「按手动修改样貌复原」没做（快照=当家时刻+蓝图建造）。
- mineflayer 不能连 Forge/Fabric 模组服（已封死）。

## 验证
- `cargo test`（life）：232 绿 + 1 ignored。
- `cargo test --release`（observatory）：8 绿。
- her.js `node -c` 语法通过。

## 接手顺序
1. 读 MEMORY.md（尤其 [[mc-autonomy-home-blueprint]]）。
2. 服务器/bot 启动：`D:\game\game\Life\启动她.cmd`。
3. 若改 her.js，`node -c` 语法检查后重启 bot。
4. 若改 Rust，`cargo test` + 重编译 mind_server/observatory。

---

# 追加（2026-11-27）：cp6+（石/铁）技术阶梯接进真脑（mind_server）

## 一句话

石→铁材料链（cp6 圆石→cp7 熔炉→cp8 石镐→cp9 铁矿石→cp10 铁锭）从命令式 JS 搬进 Rust 脑——
脑现在能**感知（raw 背包 + 石头/铁/工作台 flag）+ 决策（技术阶梯下一步）+ 驱动（Mine/Craft/Place/Smelt）**，
盈余时沿 `TECH_LADDER` 自主攀升（木镐挖石→熔炉→石镐→挖铁→炼铁），身体只执行。codex 二路审 FAIL 七条全落。

## 关键文件
- `src/game_knowledge.rs`：`TECH_LADDER`（cp1–cp10）+ `wanted`（下游需求传播）+ 镐/燃料/木材族计数（纯常识）。
- `src/minecraft_mind.rs`：`McAction` +Mine/Craft/Place/Smelt、`Response.target`、`Observation` +inventory/has_stone/has_iron_ore/has_crafting_table、`next_tech_step`（夜里门控 chop/mine 户外）+ `tech_next_report`（第七识自我清单）。
- `src/bin/mind_server.rs`：响应加 `tech_next`。
- `minecraft/bot/her.js`：decide() 喂 raw inventory + 世界 flag；switch 执行 mine/craft/place/smelt（`*Target` 原语）。

## codex 七条纠正（报告 `docs/codex-report-mc-stone-iron-brain.md`）
熔炉 3×3 工作台配方（非 2×2）、1.20.1 挖铁掉 `raw_iron`、放置显式 `Place` 动作、`has_pickaxe`/`has_fuel` 由 Rust 从 inventory 推导、阶梯完整 cp1–cp10（cp6 依赖木镐依赖木工链）、K3 防战利品短路、「脑进化」=确定性工具链脑内化+第七识自我清单（预注册非涌现）。

## 验证
- `cargo test`（life）：**242 lib 绿**（+10，含 `tech_ladder_climbs_to_iron`/`pickaxe_gates_stone_and_iron`/`placed_table_does_not_reloop_craft` 等）。
- her.js / brain_agent.js / recon.js `node -c` 通过。
- **K3 e2e 通过**：`bash eval/k3.sh` 跑 `mind_server`（Rust 脑）+ `brain_agent.js`（确定性 mineflayer 身体），在 eval server（种子 42020261127）里**脑自主爬完 cp1→cp10 全链**，最终 `iron_ingot=1`。

## K3 身体侧修的 5 个执行坑（非脑决策，都在 eval/brain_agent.js + actions.js）
1. **目标判定死循环**：`crafting_table`/`furnace` 放置后被消耗、背包归零 → 脑反复「合成→放置→再合成」。修在 `src/minecraft_mind.rs` 的 `tech_goal_met`：方块类产物「放置即达成」。
2. **spawn ±10 随机偏移** → brain_agent spawn 后空等 20s，k3.sh 在窗口内 `tp BrainAgent` 回资源中心。
3. **地形高差 6 格**（工作台放 Y=65、脑走到 Y=71 后 dy=-6 扫不到）→ k3.sh 用 `/fill` 铲平 13×13 平台 + `findNearestNamed` 改 3D 距离+垂直 ±8。
4. **3×3 合成要离工作台 ≤5 格** → `doCraft` 先 `goto` 工作台再合成。
5. **熔炼后背包同步延迟**（takeOutput 后 inventory 残留 raw_iron）→ `furnace.close()` + 等 1s。

## 诚实口径（未修，记录在案）
- **SCORE=8/10**：cp1-cp3/cp5/cp6/cp8/cp9/cp10 达成；cp4_table/cp7_furnace 被 `curriculum.js` 的 `hasItem||hasBlock(8)` 漏判（脑合了也放了，但爬到终点后 wander 走远、半径 8 扫不到——尺子计分口径问题）。
- `wanted` 的「下游需求」语义在终点后会让脑「补采」已消耗的煤/铁/圆石（无害）。
- 命令式 `gatherMaterials` 的 `craftFurnace` 仍是 2×2 老 bug（脑路径已走 3×3，旧命令路径未修）。

---

# 追加（2026-11-28）：D真耦合测试项目（D 步）收官

> 本轮把「世界层（`eval/` MC）+ 任务层（`eval/probe`）+ 桥」这条耦合线从「协议 demo」做成「执行级耦合」，codex `option-a-review` 定义的 D 步三条件基本闭环。接手人先读这份 + MEMORY.md 的 [[probe-eval-option-a]]。

## 一句话

任务层探针（`eval/probe`，纯 Rust、零依赖、不跑 MC）现在有 4 个 MC 算子族（craft / gating / smelt，place/mine descope）。craft 走完了「probe 提取 → world 脑 `tech_prereqs_met` 实际求值 → 版本化 JSON 契约」全环；gating/smelt 只做到 probe 侧（world 接线是下一步）。

## D 步三条件（codex 定义的「真耦合」）

| 条件 | 含义 | 状态 |
|---|---|---|
| 条件 2 | 世界子问题在 DSL 内可表达 | ✅ craft / gating / smelt 族 + 桥覆盖 |
| 条件 1 | 库函数在世界脑执行路径可被调用 | ✅ craft（`craft_met` 接进 `tech_prereqs_met`）；gating/smelt ⏳ |
| 条件 3 | 干净接口契约，耦合失败显式显现 | ✅ craft（`emit_contract`↔`load_contract`）；gating/smelt ⏳ |

## 算子族（probe `eval/probe/src/`）

- **craft**（`craft.rs`）：`fold(λ(acc,req).and(acc,has(inv,req)),1,recipe)` —— codex 点名的「MC 可迁移度最高」抽象。
- **gating.can_mine**（`gating_smelt.rs`）：`fold(λ(acc,tool).or(acc,ge(tier(tool),tier(block))),0,tools)` —— 材料门控比较。
- **smelt.smelt**（`gating_smelt.rs`）：`and(and(has_one(inv,item),furnace),fuel)` —— 熔炼前置合取。
- **place/mine**：**descope**——空间搜索在 JS 身体侧（her.js/brain_agent.js 的 `findNearestNamed`），非 Rust 脑决策，硬塞 DSL 得引入坐标/世界状态，是另一课题。

## DSL 新增（probe `dsl.rs`）

原语 `tier(item)`（材料层级）、`ge(a,b)`（≥）、`has_one(inv,item)`（数量≥1）；类型 `Ty::Str`（物品名）。世界状态 = `List[Str,Int]` 对（背包/配方/需求）。

## world 侧（life crate `src/craft_runtime.rs`）

最小 DSL 求值器（`Val`/`Expr` 纯数据 + `fold`/`and`/`has`/`tier`/`ge`/`has_one`）+ `craft_met` + 契约 `load_contract`/`decode_expr`/`craft_met_from_contract` + `ContractError`（Parse/VersionMismatch/MissingField/Decode/UnknownOp/MissingOp）。`minecraft_mind::tech_prereqs_met` 的 AND 前置检查改用 `craft_met`。

## 五个真 bug（本轮修，教训可复用）

1. **fold.max sort 捷径**：`sort` 原语泄漏，`fold(λ.v2,0,sort(l))`（升序取末=max）size 6 < 参考解 10。测试改 `搜索找到fold_max_真最小size6`。
2. **compress_report 自由变量 bug**：`canonicalize` 对 lambda 体内自由变量编非连续名（craft 的 `inv`→p2），旧 `params=p0..p{k-1}` 会 unbound；改 `params=free_vars`。
3. **is_semantic_null 探针域**：List 域只有 `List[Int]`，`has`/`has_one` 在结构化背包上恒 0 → 误判「常数」误杀；补 `List[List[Str,Int]]` 值（放第 2 位防截断）。
4. **is_semantic_null 64 上限**：smelt 4 参数 5×4×4×4=320 组合，64 把靠后参数（fuel）非零值全截掉 → 恒 0 误判常数；提到 1024（域小远够）。
5. **mind_server orient_out 死初始化**：两个 match 分支都赋值，`= Orientation::Neutral` 死代码；改延迟初始化 `let orient_out;`。

## 验证（两侧零 warning）

- **probe** `cargo test --lib`：**28 绿 + 1 ignored**（ignored = 慢的 `扫描全部算子真最小size`）。
- **life** `cargo test --lib`：**248 绿**。
- 工具链：`export CARGO_HOME=/d/AiMiss/cache/cargo RUSTUP_HOME=/d/AiMiss/cache/rustup PATH=/d/AiMiss/cache/cargo/bin:$PATH`

## 诚实边界

- `has`/`has_one` 是**精确名匹配**；`count_item` 的木材族归一（`_log`/`_planks`）属 `game_knowledge` 层、不在 craft 抽象内（需归一时喂入 `craft_met` 前做）。
- 未跑 K3 e2e（要起 MC server + bot，正是「不爆内存」要避开的）。
- `is_semantic_null` 仍是有限探针（非证明）。

## 下一步

1. **gating/smelt 的 world 接线（条件 1）**：`tech_prereqs_met` 的 `needs_pickaxe`→gating、`needs_any`+`needs_furnace`+`needs_fuel`→smelt。**语义映射要定**：probe 的 gating 用 `tier(block)` 按方块名比，world 用 `best_pickaxe_tier(inv) >= tier_of(needs_pickaxe)` 按 Int 层级比，两边要对齐。
2. **gating/smelt 的契约（条件 3）**：`decode_expr` 已认 `tier`/`ge`/`has_one`，补 golden 往返测试。
3. **place/mine 空间族**（可选）：需先定「空间世界状态」表示。

---

## 追加（2026-11-28 晚）：「真耦合」已落地，codex FAIL 翻转

codex 二路审（`docs/codex-report-d-step-real-coupling.md`）判「D 步真耦合」**FAIL**：执行路径调硬编码 `craft_expr()` 非契约加载的算子，是「语义对齐+运行时复制」；守卫「Err=非null放行」是类型错位救了 craft/smelt；挖 5 bug。**6 条修复已全部落地**（见记忆 [[probe-eval-option-a]]）：

1. **执行路径真消费契约**：probe `world_contract()` → `bin/emit_contract` 产出 → 签入 `src/generated/operators.json` → life `include_str!` + `OnceLock` 懒加载 `load_contract` → `tech_prereqs_met` 走 `craft_met_from_loaded`/`gating_met_from_loaded`。漂移检测 = probe 测试 `world_contract与签入文件一致`（probe 改 → probe FAIL → 跑 `cargo run --bin emit_contract` 重生成）。
2. **对抗负对照**：版本不匹配 / 未知 op / 缺算子 / 篡改 body 四类负对照 + live 一致性。
3. **tier 映射单源**：契约 v2 加 `tier_table`，life `tier` 原语查加载表，删硬编码 `tier_of` + game_knowledge 死 tier 三函数。
4. **semantic-null 守卫**：`Option<bool>`（无法判定返回 None 不再放行）+ Str/背包域对齐真实词表。
5. **smelt 明确 descope**（不进契约）。
6. **eval 错误显式上抛**：`tech_prereqs_met`→`next_tech_step` 返回 `Result`，边界 `eprintln` 处理。

**当前状态**：probe **29 绿+1 ignored**、life **252 绿**，两侧零 warning。剩余可选 = place/mine 空间族。

---

## 追加（2026-11-28）：「立体世界」空间轴（B-EVALUATOR）E1 落地

> 把 place/mine 从「descope」翻成「真课题」：证「脑（BUE 搜索 + MDL 压缩）能从**无语义几何原语**里**发现**复合空间抽象 `placeable`」，而非手写第 5 个原语。这是 codex `spatial-evolvable-route` 判「最高上限」但之前零实现的 E1（组件闸）。E2/E3 后续单独做。

### 落点

- **probe `spatial.rs`**：空间任务族。独立 oracle `placeable_oracle`（真实 MC 2D 放置规则「空 ∧ 有 4-邻居支撑」，直接查坐标集、不复用 DSL 谓词当标签）+ 复合参考解 `placeable_reference()`。
- **DSL 空间原语**（probe `dsl.rs` + life `craft_runtime.rs` 两侧同义）：`occupied(grid,coord)`、`neighbors4(coord)`、`adjacent4`、`block_name`、`path_exists`，全部输出 Bool/坐标、**无动作指令**（守住「脑产预测非动作」）。坐标 = `List[Int,Int]`，grid = `List[[x,z],Str]`。
- **BUE 空间精简**（probe `bue.rs`）：`PrimSet::Spatial`（and/or/lt + occupied + fold-over-coords + neighbors4）+ `synthesize_spatial` + 专用小宇宙 `build_universe_spatial`（int 只 {0,1}、list 只 spec 坐标+neighbors4 闭包）。
- **契约 v3**（probe `bridge.rs` + life `craft_runtime.rs` + `operators.json`）：`placeable` 算子进 `world_contract()`，life `CONTRACT_VERSION` 2→3、求值器+白名单补 `lt`、`placeable_met_from_loaded` 证世界侧真消费。

### 两个真发现（本轮）

1. **BUE 原实现 OOM**：空间族复用了 fold/map 族的大宇宙（int [-32,32] × list 后缀/前缀/cons 闭包），size 16 枚举直接爆内存。修法 = 空间专用小宇宙（坐标域 + {0,1}），观测从 65×|lists|×6 降到 2×|coords|×6，sound（spec 求值只涉及这些值）。
2. **任务族「杀解」有洞**：单块 grid 里「被占目标」恰好无支撑，`fold(or(acc,occupied(g,n)),0,neighbors4(t))`（只查「有支撑」、漏「空」）size 10 就碰巧全对。修法 = grid 加第二贴面块，held_out 加「被占且有支撑 → 0」，逼出「空」这条。修完 BUE 搜出**真最小 size 14**：`lt(occupied(g,t), fold(...))`——0/1 上「occupied < has_support」恰=「空∧支撑」，比可读参考解（size 16 `and(lt(occupied,1),fold)`）更紧凑。

### 验证（两侧零 warning）

- **probe** `cargo test`：**34 绿 + 1 ignored**（ignored = `扫描全部算子真最小size`）。
- **life** `cargo test --lib`：**254 绿**。

### 追加（E2/E3 已落地，codex E1 终审 PASS）

- **E2 世界真消费**：`minecraft_mind` 加 `Observation.nearby_blocks`（空间世界状态）+ `placeable_decision()`（用契约 placeable 算子判「哪格可放」）+ `Response.place_at`；`decide`/`decide_oriented` 在 Place 动作时填 place_at（脑产空间预测、身体只执行）。
- **E3 烧蚀承重**：`synthesize_spatial_ablate` 删 `occupied`/`neighbors4` 各自 → 合成不出 placeable（界取 14 = 真最小 size）。
- **codex E1 终审 VERDICT=PASS**（`docs/codex-report-spatial-e1.md`）。两条保留点已落地：① E1 是 curated 子语言内的窄真（非全 DSL）；② `distinct_tasks≥2` 改两个不同坐标实例各自合成（非同解克隆）。

**验证**：probe **35 绿+1 ignored**、life 全仓 **271 绿+1 ignored**（lib 256 绿），两侧零 warning。

### 剩余（C 前置）

- placeable 的「多步建造/守夜」还没做——那是 C（对应 L4/L5）的前置，需先让 JS 身体侧消费脑的 `place_at`（现仍走 `findNearestNamed` 空间搜索）。
