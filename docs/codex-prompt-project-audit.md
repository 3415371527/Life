你是对抗评审（第二路）。不放水。逐条结论，末行 `VERDICT=PASS/FAIL`。

# 项目现状（供审计，非自夸）
AYANE = 「一个脑子（life Rust crate）× 两个身体（2D 观测站 + Minecraft mineflayer bot）」。核心模块：

**Rust 脑（life crate，src/）**：
- `soma.rs`：代谢体，能量[0,200]、能量≤0 即死、Eat/Rest/Explore、`HOMEOSTATIC_SETPOINT=100`。
- `mind.rs`：FEP 目标派生，alaya 进 expected_free_energy。
- `alaya.rs`：第八识阿赖耶识，24 种子（8效价桶×3动作），`perfume` 熏习、`bias` 业力、`self_list` 自我清单。
- `memory.rs`（快记忆=前六识）、`associative.rs`（联想）、`consolidation.rs`（巩固=recall→SNN→alaya→level）。
- `coupling.rs`：体脑耦合，`valence = soma.energy() - SETPOINT`。
- `drives.rs`：`energy_urgency` + `needs_to_drives` + `arbitrate`（阈值 argmax）。
- `minecraft_mind.rs`：MC 情感反射，`decide_oriented` 定 goal → `utility_decide` 效用 argmax 定动作；情绪 valence/fear 已喂进 utility_decide。
- `game_knowledge.rs`：危险/食物/危险方块表 + `CRAFTING_KNOWLEDGE` 合成常识 + `COOKABLE_FOOD`。
- `identity.rs`：stimulus_id 跨身体命名空间（含 `COMMAND=200`）。
- `pipeline.rs`：`SharedBrain`（associative + consolidator + items），`self_list` 读 consolidator.alaya。
- `bin/mind_server.rs`：TCP 17322 NDJSON，`decide_oriented` + self_list 附响应。

**2D 观测站（web/desktop/src/sim.rs）**：
- 能量经济（rest + Food 2.0 + 负速度修复）；死亡+重生（能量≤0 死，重生保留 brain/genome，死亡经验 feed 共享脑）。
- 内环 7 边 E1-E7（能量→分辨率/视界/探索、误差→唤醒、唤醒→温度、记忆→预测、效价→决策）。
- 进化（genome 三参数 + generation；**fitness 恒 100**）。

**MC 身体（minecraft/bot/her.js）**：
- Needs：`hunger = 1 - bot.food/20`（挂钩真实食物条）、thirst/cold 独立。
- 决策（Rust mind_server decide_oriented）；动作原语（砍/合成/烤/捡/喝/吃/猎/耕/剪/挤奶/建房/蓝图建房）。
- wander 目标缓存；聊天监听（命令→动作）；command.json 轮询（观测站命令通道）。
- 会话记录 chat-history.json；`pendingCommandOutcome`（命令后果→共享脑）。
- 蓝图库（6 个 MineColonies 拆解 vanilla 蓝图）；材料链（砍树→合成→挖圆石；玻璃/床/熔炉标「预置」）。

**观测站 HTTP（web/desktop/src/main.rs）**：/api/chat（LLM + 命令检测，命令写 command.json 不调 LLM）、/api/state、/api/edges、/api/chat/history、/api/introspect（LLM，前端已改本地池）。

# 请逐条审计（不放水）
1. **链路不完善**：列出所有「断链/半闭环」——例如：会话内容→记忆→决策、情绪→行动效用、死亡→代际传承、材料链→蓝图、2D↔MC 状态共享、alaya→决策。逐条标「只差最后一环」vs「根本没接」。
2. **参数/数值机制没耦合打通**：列出所有「两套尺度各自为政」——例如：2D 能量(±100) vs MC 食物条(0-20) vs valence(-1..1)；soma 的 HOMEOSTATIC_SETPOINT vs minecraft_mind 的 food<6 硬阈值；drives.rs 的 arbitrate vs utility_decide 的 argmax。哪些需要统一尺度/单一权威？
3. **工作遗漏**：列出所有「该做没做」——例如：第七识末那/自我清单暴露、种植原语（mineflayer 协议墙）、玻璃烧制/剪羊毛、进化 fitness 恒 100、跨身体 alaya 共享、2D energy 与 MC food 的真正挂钩。
4. **推进优先级**：按「最高上限 + 真耦合 + 可实现」给下一步排序（前 3 项，给理由）。

末行 VERDICT=PASS/FAIL
