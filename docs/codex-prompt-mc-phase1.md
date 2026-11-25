你是对抗评审（第二路）。不放水。逐条结论，末行 VERDICT=PASS/FAIL。

背景：上一轮你审「Minecraft 作为七性×三方耦合场景」的架构给了 PASS，四条承重 + 三条纪律（主循环不进 LLM/像素、心智永不离开 Rust、先落地 MC 再抽通用接口）。本轮按命题E 的最小闭环落了 Phase 1，请审。

Phase 1 已实现：

1. **Rust 心智服务**（`src/minecraft_mind.rs` + `src/bin/mind_server.rs`）：
   - `Observation { health, food, is_night, threat_distance, has_food }`（语义感知，非像素）。
   - `decide(obs, risk_aversion) -> Response { goal, valence, arousal, curiosity }`：威胁→flee（本能，先于 FEP）；效价=食物映射；唤醒=夜晚+低血；好奇=1/(1+风险厌恶)；目标用风险厌恶塑形的探索阈值直接映射（深度亏空→eat、盈余+冒险→explore、亏空→eat、盈余+谨慎→rest）。
   - `mind_server`：TCP 127.0.0.1:17322，NDJSON 请求/响应，无状态。
   - 依赖只加 `serde_json`（纯 Rust，无网络，不碰红线）。

2. **Node 接线**（her.js）：
   - `decide()` 删除硬编码分支，改为：语义感知（mineflayer 状态→Observation）→ `mindRequest`（TCP）→ Response→动作原语（flee/eat/explore/rest）。
   - 执行层仍是原语（eat=consume、hunt=打猎、flee=反向跑、wander=随机目标），决策层由 Rust 心智出。

3. 测试：全仓 200 测试 0 失败（新增 minecraft_mind 6 条：威胁→flee、饿→eat、盈余+冒险→explore、谨慎→rest、JSON 序列化/解析）。端到端 IPC 实测：威胁→{"goal":"flee","arousal":1.0}、饿→{"goal":"eat","valence":-0.7}、盈余→{"goal":"explore","valence":0.8}。

逐条裁决（PASS/FAIL + 承重杀线）：

命题1：`decide` 的映射（威胁→flee、饿→eat、盈余→explore、谨慎→rest）是否正确？「风险厌恶塑形探索阈值」是否真的可测（谨慎者不探索、冒险者探索）？有没有隐藏的硬编码残留？

命题2：`mind_server` 的 TCP NDJSON 协议是否够用（无状态、每帧一请求）？还是该用 HTTP/共享内存/其它？有没有并发/超时/半包的风险？

命题3：her.js 的 `decide()` 现在「决策由心智出、执行是原语」——这是否满足「拆硬编码靠心智」的承重杀线？还是仍有硬编码分支在兜底？

命题4：Phase 1 的最小闭环是否已满足命题E 的验收（存活/进食/逃命/探索由心智驱动）？还是缺了哪块？下一阶段（游戏常识 Know 层、更完整的通用操作接口）该怎么排？

末行 VERDICT=PASS/FAIL。
