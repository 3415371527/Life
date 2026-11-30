逐条裁决如下（都对照了 `minecraft/bot/her.js`、mineflayer 与 vanilla 1.20.1 服务端字节码实测）。

**1. 站位语义 + 分层平台 — PASS（语义成立，reach 数字要改）**
- 语义修正成立：`nearestStandCell` 第三参本来就是 feetY（`below=blockAt(tx, feetY-1)`），当前 `placeBlueprintBlock` 传 `ay` 才是根因（`minecraft/bot/her.js:434`）。改成 `standY` 正确且必须。
- reach 假设不准：4.5/5 是 vanilla **客户端**瞄准距离（生存 4.5、创造 5.0）。mineflayer 不发客户端检查，直接发 `block_place`。实测 1.20.1 服务端 `ServerGamePacketListenerImpl` 只有一个 `MAX_INTERACTION_DISTANCE = 6.0`（平方 36，无创造分支），放/挖/右键方块都按它（眼睛→命中点/方块中心）。
- 因此实际判定距离 ≈6.0。站地板（feet=oy+1）相邻格可放到 y=8（5.47<6.0），y=9 才超；按 4.5 也能放到 y=7。"y≥6 必须脚手架"是过度保守，不致命但会多做无用功。

**2. pillarUp — FAIL（顺序反了）**
- "放脚下一格→跳上"是错的。站立时目标格（脚所在格）被身体占据，服务端因新方块与玩家 AABB 相交拒绝，`placeBlock` 抛 `Server refused to place`（`node_modules/mineflayer/lib/plugins/place_block.js:42`），第一块脚手架就卡死。
- 正确惯用法是"先跳、腾空后放脚下、落地再重复"：`setControlState('jump', true)`，等 `bot.entity.position.y > 原脚层` 时放，参考块取 feet-1、face up（dest=feet 层）。这正是 mineflayer-pathfinder 1x1 tower 的写法（`movements.js:548` 的 `jump:true` + `index.js:542-544` 的 `canPlace = placingBlock.y+1 < bot.entity.position.y`）。
- 还需 equip、落地检测、失败重试；固定 800ms 跳窗不可靠。

**3. 分段搬柱 vs 墙顶走 vs 2宽走道 — FAIL（最优不是搬柱）**
- 结论：**2 宽脚手架走道**最不易翻车，其次分段搬柱，墙顶走直接否（方案拒绝墙顶是对的）。
- 分段搬柱每层约 10 段 × 多层 → 上百次上下柱，状态切换最多，且依赖条目 2 这个高风险原语；中途卡住会留孤柱、人困柱顶。2 宽走道只起少量柱，之后全程在稳定 2 宽面上行走放置，拆架按层退，故障面最小；多耗的泥土/圆石很便宜。

**4. 脚手架列选址 — FAIL（思路可行，两处必踩坑）**
- "墙外+1、脚底实心"本身能通过 `nearestStandCell`（below=柱顶实心、at/above 空气），柱顶是合法 stand cell。
- 坑 1：`nearestStandCell` 搜索半径硬编码 ±3（`minecraft/bot/her.js:452-453`）。柱在段中心只能覆盖 ±3；"约 9 格分段"两端 ±4 的目标找不到柱 → 跳过。要么扩半径，要么段长≤7（中心±3）。
- 坑 2：`placeBlueprintBlock` 的 `already` 与 `goto` 现在都用 `ay`（`minecraft/bot/her.js:437,439`），改 standY 后必须同步，否则人在柱顶仍被判"不在位"→ `goto(GoalNear(..., ay, ...))` 让 pathfinder 去撞墙/爬 1 宽路径。地面接近用 `GoalNearXZ`，柱上永远短路不调 pathfinder。
- 柱位还要对全部蓝图块（所有 y）做冲突检查，并保证脚底一层实心。

**5. 整体能否放上 y=2..9 墙 — FAIL（按方案文本做不到）**
- 卡点：y≥6 第一步 pillarUp 顺序反（条目 2）→ 起不了柱 → y=6..9 全跳过；起柱后 ±3 半径 vs ~9 段 → 每段两端跳过。
- 材料映射：`wall_torch` 无对应物品（实测 `itemsByName['wall_torch']` MISSING），y=2/4/5 的 22 个墙火把在 `placeBlueprintBlock` 直接 `return false`（`minecraft/bot/her.js:424,432`）；`torch` 也只有站桩版、按 top-face 放。这是"放不上"，不是朝向错。
- y=6..9 大量 fence/slab/stairs 非满块，作 reference 的支撑链不稳，会有额外被拒。
- 修掉 1+2 后：y=2..5 能全放（站地板），y=6..9 的 log/planks 满块骨架能放，fence/slab/stairs 默认朝向可占格，wall_torch 仍缺材料映射。所以是"墙骨架可达、全量放上做不到"。

VERDICT=FAIL