读完全链路代码（`src/drives.rs`、`src/minecraft_mind.rs`、`web/desktop/src/sim.rs`、`minecraft/bot/her.js`、`src/bin/mind_server.rs`、`src/mind.rs`、`src/pipeline.rs`）后，逐条给结论。

**Q1 梯度欲望 ≠ 把阈值 argmax 改成连续效用；真正增量在别处**
- 驱动层**本来就是连续**的：`energy_urgency` 是线性 `(25−energy)/25`，hunger/thirst/cold 是 0..1 恒等映射，见 `src/drives.rs:26`、`src/drives.rs:31`；`arbitrate` 只做 argmax 选择，见 `src/drives.rs:56`。把 0/1 换成 0..1 没有增量——这已经存在。
- 用户背景里「2D 站用 drives+arbitrate」是**误读**：2D 主循环根本没调 drives.rs，真实选目标是 `if hunger>seek_threshold else if thirst>0.5 else if cold>0.5` 的阈值 if/else，见 `web/desktop/src/sim.rs:600`；`needs_to_drives/arbitrate` 全仓库只在一个测试里出现，见 `src/pipeline.rs:290`。
- 真正的非连续/写死点不在驱动层，在 MC 决策两层：`decide` 用 `RECOVER_VALENCE_FLOOR`/滞后阈值把连续效价量化成 4 个 goal，见 `src/minecraft_mind.rs:279`；`utility_decide` 的动作分值是**写死常数** 0.5/0.4/0.3/0.25/0.35/0.05/0.1，与需求强度无关，见 `src/minecraft_mind.rs:225`。
- 完整 FEP 已有连续效用（`act_by_free_energy` 最小化期望自由能，`src/mind.rs:329`），但 `minecraft_mind.rs` 明确**不实例化 `Mind`**，只复用阈值常量（文件头自述，`src/minecraft_mind.rs:5`）。
- 结论：梯度欲望的真实增量应是「把 valence/fear/arousal 喂进 action 效用 + 去掉 goal 层硬阈值」，而不是再平滑一次驱动。按送审措辞（「改 argmax→连续效用」），增量趋近于零。

**Q2 审美/安全感/满足感：只有一条真闭环，其余是伪需求**
- 判据（两条同时满足才算真）：(1) 动作改变某个状态量 S；(2) S 恰好是选择该动作的驱动/效价的输入，且下一 tick 被重新读入、降低紧迫度。只改世界不改脑输入 = 表演。
- 满足感/饱足：**真闭环**。`eat()` 改 `Needs.hunger` 和服务器 `bot.food`，下一帧 valence 重算，见 `minecraft/bot/her.js:275`、`src/minecraft_mind.rs:259`。
- 安全感：对「威胁」真（敌近→fear→flee/fight，有真实距离闭环）；对「建房子获得安全」**伪**——没有任何代码把「室内/有墙」映射成 cold/fear/threat 下降，cold 只随夜晚和附近光/树变化。
- 审美：**伪**。`Aesthetics` 只活在 2D `mind.rs` 的探索强度里，没接到 `minecraft_mind.rs` 或 her.js；`build_hut` 只在控制台手动 `build` 命令里触发，见 `minecraft/bot/her.js:470`，自主决策 `decide()` 无此分支。
- 种植→收获→吃→满足：**链是断的**。全仓库无 seed/farmland/hoe/place-seed 代码；`farmOnce` 只会收已有成熟作物，见 `minecraft/bot/her.js:878`。「种植」这步不存在，所以用户说的「真耦合」目前不成立。

**Q3 原地打转根因：主要是决策缺陷，不是纯环境边界**
- 「看到物资不采集」是**决策缺陷**：Collect(0.5)/Chop(0.4)/Farm(0.3) 只挂在 goal=`rest` 下，而 `rest` 要求 valence≥0（舒服）；一旦饿了 valence 为负，goal 只剩 eat/explore，砍树/采集**永远不可达**——身边有树也不会砍，见 `src/minecraft_mind.rs:225`、`src/minecraft_mind.rs:279`。
- 打转的第二个缺陷：`explore` 每 300ms 调一次 `wander()`，每次重掷新随机 `GoalNearXZ` 目标，上一目标没到就被替换，见 `minecraft/bot/her.js:688`、`minecraft/bot/her.js:1196`；这是布朗式重定标，不是环境导致的。
- mineflayer 能力：**能采集**——`bot.dig`、`bot.placeBlock`、靠近自动拾取都已实现（`chopNearestTree` `minecraft/bot/her.js:1000`、`collectDrops` `:829`）；**不能种植**——没有任何种植原语。「无配方合成 GUI」是误称：`bot.recipesFor`+`bot.craft` 走的是 vanilla 协议 2×2 合成，不需要 GUI，见 `minecraft/bot/her.js:1021`。「制造食物」不是协议墙，是**没实现**（无熔炉/烹饪代码）。
- 结论：梯度欲望单独**解决不了**「不采集」。要改的是 goal 门控（让砍树/合成在饥饿态可达，且有一条 chop→craft→cook/eat 的真实链条）+ 补种植原语；只加连续权重不重接门控，观察上没有任何变化。

**Q4 断点定位：状态→情绪已通；缺的是情绪→行动效用**
- 状态→情绪：**已通且连续**。valence/fear/arousal 由 food/thirst/cold/health/night/threat 直接算出，见 `src/minecraft_mind.rs:259`。
- 情绪→goal：**半通但阈值化**。`decide` 用 FLOOR/滞后阈值量化，硬威胁→flee，见 `src/minecraft_mind.rs:279`。
- 情绪→行动效用：**断**。`utility_decide(goal, obs)` 只读 goal 和 Observation 的数值/flag，**根本不读 `Response.valence/arousal/fear`**；它用的是写死常数和 `food<6/thirst>0.5/health>10` 硬切，见 `src/minecraft_mind.rs:203`。情绪算完在行动层被丢弃。
- 附带断点：`decide_oriented` 里 `Approach` 分支是空操作，正学习永远不驱动趋近，只有 Avoid→flee 生效，见 `src/minecraft_mind.rs:321`。
- 结论：缺的是「情绪→行动效用」这一环。送审方向碰对了，但必须把效价/恐惧/唤醒作为 `utility_decide` 的权重输入，否则梯度欲望仍是空转。

**Q5 没有奖励回路时，审美/满足感建房 = 表演**
- 现状就是表演：`build_hut` 只能手动触发、放方块不改变任何驱动读取的状态（cold/fear/valence 不变），见 `minecraft/bot/her.js:470`、`minecraft/bot/her.js:1165`。
- 客观杀线（数字，不靠感觉）：
  - **闭环审计**：对每个候选驱动定义 `前置状态S → 动作A → ΔS`，要求 ΔS 被「选择 A 时读的那个传感器」重新读回。建房子必须有 `sheltered(blockGrid)` 状态并实测 cold/fear 显著下降，否则不是驱动力。
  - **剂量-反应**：记录需求强度与动作频率的单调关系。例如 chop 在 food∈[0,6) 应显著高于 food∈[12,20]（因为有 chop→craft→cook 链）；若频率与需求无关，就是写死动作。
  - **消融**：去掉该驱动权重后动作频率应降到基线/偶然；写死动作的频率不随权重变化。
  - **因果顺序**：种植必须 `planted→matured→harvested→eaten` 计数全递增，且 `hunger` 只在 eaten 后下降，否则就是动画。

**总评**
- 第一项（梯度情绪欲望）方向对，但把增量说错了：驱动层已连续，真正的断点在「情绪→行动效用」和 goal 层阈值，送审没点中。
- 第二项（审美/安全感/满足感→种植/建房）按现状是伪需求：种植原语不存在、建房仅手动、无任何状态回馈闭环。
- 未先修复「rest 门控导致饥饿态不采集」和「wander 每 tick 重定标」这两个决策缺陷前，加多少欲望都不会改变可观测行为。

VERDICT=FAIL