你是对抗评审（第二路）。不放水。逐条结论，末行 `VERDICT=PASS/FAIL`。

# 背景
AYANE 有两套身体：2D 观测站（`web/desktop/src/sim.rs`）和 Minecraft 身体（`minecraft/bot/her.js`）。当前动机系统：

- **2D 观测站 drives（`src/drives.rs`）**：`energy_urgency(energy)` + `needs_to_drives(energy, hunger, thirst, cold)` → 4 个驱动 → `arbitrate` 取 max（**阈值式 argmax**，非连续）。
- **MC 身体（`her.js`）**：需求 hunger/thirst/cold 慢涨 → 决策**阈值式**（饥饿>阈→eat、渴>阈→drink、敌近→flee、否则 explore）。情绪 valence/arousal/fear 由 Rust `decide_oriented`（`src/minecraft_mind.rs`）从 food/thirst/cold 反射出。
- **现状问题**：MC 里她原地打转、看到物资不采集、不去制造食物。已记录的诚实边界：出生点 80 格内无被动动物（没猎物）、mineflayer 是 vanilla 协议（无 Forge 模组、无配方合成 GUI）。

# 用户提议（送审）
1. **梯度情绪欲望**：求生/求食欲望随「饿了、生命值越来越低」**连续加重**（不是二值阈值），影响下一步行动。
2. **加更多欲望/常识**：审美、安全感、满足感等 → 驱动她**种植、造房子**等行为。

# 逐条问题（对抗审，不放水）
1. 「梯度欲望」是否等价于「把 drive 从阈值 argmax 改成连续效用函数」？现有 FEP/utility_decide 已经是效用 argmax，梯度欲望的**真正增量**是什么？（还是只是把 0/1 换成 0..1 的平滑？）
2. 「审美/安全感/满足感」欲望：哪些有**真实行动闭环**（种植→收获→吃→满足，是真耦合），哪些是**伪需求**（无真实机制支撑，只是写死的动作动画 = 伪生命）？给判据，别让「驱动力」变成「表演」。
3. MC 原地打转的根因：是「环境无猎物/无合成」的**诚实边界**，还是**决策缺陷**？梯度欲望能否解决「看到物资不采集」？——mineflayer 能不能真的「采集方块/种植」？若 mineflayer 做不到，加多少欲望都是空转，先把这个说清。
4. 情绪→驱动力：现有「饿/伤/死多」状态**已经**映射到情绪（效价/恐惧）了吗？缺的是「状态→情绪」这一环，还是「情绪→行动效用」这一环？逐环指出断点。
5. 诚实边界：在没有真实「奖励回路」时，「审美/满足感驱动建房」会不会变成「表演性行为」（伪生命）？如何用客观数字杀线区分「真驱动力」vs「写死的动作」？

末行 VERDICT=PASS/FAIL
