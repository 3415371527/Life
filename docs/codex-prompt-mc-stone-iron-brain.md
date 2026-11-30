你是对抗评审（第二路）。不放水。逐条结论，末行 `VERDICT=PASS/FAIL`。

# 背景

项目 `D:\game\game\Life`：AYANE 赛博生命体。架构三分：
- **真脑 = mind_server（Rust）**：`src/bin/mind_server.rs` 起 TCP 服务，每决策帧接 `Observation`，跑 FEP（pipeline=soma/mind/alaya），`src/minecraft_mind.rs` 的 `decide()` 出 goal（flee/eat/explore/rest），`utility_decide(goal, obs, resp)` 把 goal 分解成具体 `McAction`。
- **身体 = her.js（Node mineflayer）**：只做感知（构造 Observation 的 bool flag：has_log/has_drops/has_crop/has_sheep/has_cow/has_furnace 等）+ 执行（switch 在 McAction 上跑原语）。
- **游戏常识 = `src/game_knowledge.rs`**：`HOSTILE_MOBS`/`EDIBLE_ITEMS`/`CRAFTING_KNOWLEDGE`（`cobblestone→furnace/stone_pickaxe`、`oak_planks→stick/crafting_table` 等，但**是死数据**，只被 JS 镜像做自我表述，没进任何决策）。

当前 `McAction` 只有 12 个：Fight/Flee/Eat/Drink/Collect/Chop/Farm/Shear/Milk/Cook/Rest/Explore。**没有 Mine/Craft/Smelt**。`Observation` 没有石头/铁/镐/背包数量的感知。

石→铁材料链（cp6 圆石→cp7 熔炉→cp8 石镐→cp9 铁矿石→cp10 铁锭）现在**只在命令式 JS 里**（her.js 的 `mineBlock`/`craftFurnace`/`smeltIron`/`gatherMaterials`，靠聊天命令/command.json/本地控制通道触发；eval/climb_agent.js 命令式爬到 cp6 就断）。

用户指令：「cp6+（石/铁）把这些模块接进真脑（mind_server）脑进化」。

# 我的方案（请逐条审）

**目标**：把石→铁工具链变成脑能感知、能决策、能驱动的自主能力；身体只感知+执行。诚实口径：技术阶梯是 Minecraft 确定性常识（木镐挖石、石镐挖铁、熔炉需燃料），不是脑「自发发现冶金」；「脑进化」= 脑的 capability 沿预注册阶梯攀升，不是涌现式发现。

## 1. game_knowledge.rs 加「技术阶梯」数据 + 配方数量表

```rust
pub struct TechStep {
    pub id: &'static str,            // 对齐 eval/curriculum.js 的 checkpoint id
    pub goal_item: &'static str,     // 产物（背包里有才算达成）
    pub action: &'static str,        // "mine" | "craft" | "smelt"
    pub target: &'static str,        // mine: stone/iron_ore；craft: furnace/stone_pickaxe；smelt: iron_ingot
    pub needs_items: &'static [(&'static str, u32)], // 前置物品(name,最少数量)
    pub needs_pickaxe: &'static str, // 前置镐材质 ""/wooden/stone（挖矿门槛）
    pub needs_near_block: &'static str, // 前置附近方块 ""/stone/iron_ore
    pub needs_table: bool,           // 前置工作台
}
```

阶梯（我决定做成**完整 cp2–cp10**，因为 cp6 挖石需要木镐，木镐需要 cp2–cp5 的木工链，硬从 cp6 起是假的）：

- cp2_plank: craft oak_planks，needs 1 oak_log
- cp3_stick: craft stick，needs 2 oak_planks
- cp4_table: craft crafting_table，needs 4 oak_planks（并放置）
- cp5_pick: craft wooden_pickaxe，needs table + 3 planks + 2 stick
- cp6_cobble: mine stone，needs wooden_pickaxe，near stone
- cp7_furnace: craft furnace，needs 8 cobblestone（并放置）
- cp8_stonepick: craft stone_pickaxe，needs table + 3 cobble + 2 stick
- cp9_ironore: mine iron_ore，needs stone_pickaxe，near iron_ore
- cp10_ingot: smelt iron_ingot，needs (iron_ore≥1 或 raw_iron≥1) + furnace(已放置) + fuel

## 2. McAction 加 Mine/Craft/Smelt；Response 加 `target: Option<String>`

脑决定「挖什么/合什么/炼什么」（target），her.js 只执行 `mineBlock(target)`/`craftAndPlace(target)`/`smelt(target)`。`craftAndPlace` 对 crafting_table/furnace 这种方块类产物自动放置（这是身体侧执行细节，不是决策）。

## 3. Observation 加感知：raw 背包计数 + 石/铁/工具 flag

- `inventory: HashMap<String,u32>`（名字→数量，身体已有 `bot.inventory.items()`，raw 喂脑，脑按配方算够不够，**配方数量知识留在 Rust**，不留在身体）
- `has_stone` / `has_iron_ore`（附近有可挖方块）
- `has_pickaxe`（任一镐）/ `has_stone_pickaxe`（石镐+，挖铁门槛）
- `has_crafting_table`（附近已放置）/ `has_furnace`（已有，复用）
- `has_fuel`（背包有煤/木炭/原木/木板）

## 4. utility_decide 加「技术攀升」分支

当 goal=="rest"（盈余、无生存急需）且无其它工作机会时，走 `next_tech_step(obs)`：遍历阶梯，返回第一个「产物尚未达成且前置满足」的 step，映射成 Mine/Craft/Smelt + target。生存（flee/eat）永远压过技术攀升。

## 5. 杀线（预注册，客观数字）

- **K1（Rust 单测，阶梯正确性）**：给定感知状态，`next_tech_step` 返回正确的下一步；负对照：缺木镐时 cp6 不可达、缺石镐时 cp9 不可达（门控硬）；从「只有 oak_log」起逐步喂产物，能单调走到 iron_ingot（完整阶梯可达）。
- **K2（Rust 单测，决策优先级）**：盈余→出 Mine/Craft/Smelt；饿/有威胁→不出技术动作（生存压过攀升）。
- **K3（集成/eval）**：脑驱动的 agent 在 eval bench 里 checkpoint score 从当前（脑只能砍树≈cp1）升到 ≥cp6（圆石），且能到 cp7+（熔炉/石镐，若世界有铁则 cp9/cp10）。

# 逐条问题（请给结论 + 承重杀线，不得放水）

1. **「脑进化」口径**：把「脑沿确定性技术阶梯攀升」标成「脑进化」是否诚实？还是必须诚实标注为「脑接进确定性工具链（常识），非涌现式发现」？有没有更贴「最高上限且诚实」的定位（例如把它接成 FEP 的「内部模型/自我清单第七识」的一部分，脑知道自己「会了什么、缺什么、下一步造什么」）？

2. **技术阶梯放哪**：阶梯数据 + 配方数量放 game_knowledge（纯常识），`next_tech_step` 决策放 minecraft_mind（懂 Observation）——这个分层对不对？还是应该独立 `src/tech.rs`？

3. **完整 cp2–cp10 还是只 cp6–cp10**：我主张完整（cp6 挖石依赖木镐依赖木工链），只做 cp6+ 是假起点。对不对？

4. **craftAndPlace 自动放置（crafting_table/furnace）算不算把决策泄漏进身体**？还是应该显式加 `Place` 动作/步骤？

5. **raw inventory 计数 vs 身体预烘焙 bool flag**：我选 raw 计数（配方知识留 Rust，更高上限更诚实）。有没有坑（Observation 膨胀 / serde / 隐私）？还是身体预烘焙「cobblestone≥8」这类语义 flag 更贴现有 has_log/has_drops 模式？

6. **MC 事实**：木镐挖石、石镐挖铁、无镐挖石不掉、熔炉=8圆石 2×2、石镐=3圆石+2木棍 3×3 工作台、铁矿石熔炼需燃料——我列的对不对，还漏了什么门槛（熔炉燃料必须是煤/木炭还是木板也行）？

7. **杀线 K1–K3 是否承重可证伪**：K3 的「世界有铁」是不是会被种子/战利品短路（codex 之前审 rich-curriculum 已指出宝箱铁锭/铁傀儡掉铁会短路铁链）？要不要把 K3 收紧为「由本脑挖到的铁矿石熔炼成的铁锭」+ 关战利品？

VERDICT=
