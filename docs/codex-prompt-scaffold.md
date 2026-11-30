你是对抗评审（第二路）。不放水。逐条结论，末行 `VERDICT=PASS/FAIL`。

# 背景

AYANE 是 mineflayer 机器人（`D:\game\game\Life\minecraft\bot\her.js`），连 vanilla 1.20.1 server。要她从 MineColonies 拆解出的 vanilla 蓝图（`blueprints/*.json`，JSON 块列表 `{x,y,z,block}`）自动建房子。市政厅 townhall：26×17 占地、17 层高、1057 块（y=0 有 486 块地板，墙到 y=9，尖顶 y=17）。

# 现状（已修一半）

`buildBlueprint` 按 y 分层、近到远铺；每个方块调 `placeBlueprintBlock(b, ax, ay, az)`：找材料→`nearestStandCell(ax, az, ay)` 找「脚站 ay 层、脚下 ay-1 实心」的相邻格→走过去→`placeBlock(ref, up)`。

已知能跑通：y=0 地板（站原地、脚下实心）、y=1 墙（站地板上）。

**卡点**：`nearestStandCell` 要求「脚站目标层 ay」，但 1 格厚的墙到 y≥2 时，目标层相邻格脚下（ay-1）是空气（墙只有 1 格宽、dx=dz=0 被排除），找不到站脚点 → 全跳过。原版因此 placed=0、回报「我做不到」。墙 y≥6 也超出手臂 4.5 格。

# 我的方案（脚手架垫高爬高）

1. **修正站位语义**：`nearestStandCell(ax, az, standY)` 的 `standY` 改为「她脚该站的层」，不再等于目标层 ay。分层选平台：
   - y=0 地板：`standY = oy`（站原地面）。
   - y=1..5：`standY = oy+1`（站已铺好的地板上，够到上方 4.5 格，覆盖 y=1..5）。
   - y≥6：`standY = 脚手架顶`（垫高到目标下方 2 格内）。

2. **脚手架柱 primitive**（垫高/拆架）：
   - `pillarUp(targetFeetY)`：站在脚手架列上，重复「把脚手架块放脚下一格 → 跳上 → 再放」直到脚到 targetFeetY；记录每个脚手架块坐标进 `scaffoldBlocks` Set。
   - `pillarDown()`：把 `scaffoldBlocks` 从高到低挖掉，回收材料，下降回地面。

3. **脚手架列选址**：选蓝图占地**外沿**、与墙相邻 1 格、脚下地面实心、且不与任何蓝图块冲突的列（如墙外 +1 格）。

4. **横向够不到**（单柱 reach≈4.5，覆盖约 9 格墙段）：v1 采用「分段搬柱」——每层把墙按 ~9 格分段，柱够完一段就 `pillarDown` 搬到下一段再 `pillarUp`。不采用「走 1 格宽墙顶」（坠落风险高）。

5. **脚手架材料**：圆石或泥土（gatherMaterials 已有圆石，泥土随处有），用背包里 ≥ 半组的那种，避免占用建筑主料。

6. **诚实边界（保留）**：楼梯/栅栏/门的朝向不处理（放默认朝向）；y=17 孤立尖顶若旁边无脚手架可站就跳过；最终回报 `放了 N/total 块`，不谎报完成。

# 请逐条裁决

1. 「修正站位语义 + 分层选平台」是否成立？y=1..5 站地板上够到 4.5 格这个 reach 假设在 mineflayer survival 下准不准（reach 到底是 4.5 还是 5、放方块的实际判定距离是多少）？
2. `pillarUp` 的「放脚下一格→跳上」在 mineflayer 里靠 `placeBlock` + 路径跳能不能稳定实现？有没有现成的 jump/pillar 惯用法会踩坑（比如放方块在脚下会被服务器拒、跳跃判定位移不够）？
3. 「分段搬柱」vs「沿墙顶走」vs「建 2 宽脚手架走道」哪个才是承重最小、最不易翻车的 v1 选择？给结论。
4. 脚手架列选址「墙外 +1 格、脚底实心」会不会被 `nearestStandCell` 或 pathfinder 的 1 格宽路径规划坑（够到墙但站不稳）？
5. 这个方案整体能不能让 townhall 墙 y=2..9 真的被放上（哪怕楼梯/门朝向错）？若不能，卡在哪一层/哪一步？

VERDICT=PASS/FAIL
