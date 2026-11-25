先说明证据基础：我尝试直接复核 `sim.rs` / `Cargo.toml`，但本环境的命令执行通道启动失败（orchestrator helper 报错），无法读本地文件，故以下以你给出的「已核实」事实为基准，并外部核验了关键版本事实——mineflayer 官方文档当前支持 1.8 到 26.1（1.20.1 在内）；prismarine-viewer 明确提供 first-person + 本地 webserver（默认端口 3000）模式。

1. **方案 A 是否「最高上限 + 最真 + 真耦合 + 可实现」——方向对，但藏着一个硬塌点。** A 确实是三者里唯一让「她」成为真实世界实体的方案，天花板和真实性排序 A ≫ C > B 无争议。但「可实现」要拆开：A 对「一个**新建的 vanilla 1.20.1 世界**」可实现；A 对「**已装好的 Forge/Create 世界**」不可实现。mineflayer 只讲 vanilla 协议，不实现 FML（Forge Mod Loader）握手；即便个别配置下 vanilla 客户端能被 Forge 服务端放行，Create 的方块/实体在 mineflayer 的方块模型里是「未知块」，寻路直接失效。所以你方案 A 里「起 vanilla 服务器」这句是对的，但它同时悄悄把需求 1 的「接进 Minecraft」从「用户已下好的 Minecraft」替换成了「另一个 Minecraft」。这不是技术塌，是**口径塌**，必须摆到台面上。

2. **Forge/Create 复用 vs 新建 vanilla——技术上没得选，只能 vanilla，但这是需要用户签字的口径变更，不是默认可做的事。** mineflayer 驱动 Forge 1.20.1 Create 服不可靠，且 Create 世界对 bot 不透明，所以「bot 当新身体」这条路强制 vanilla；想展示「用户那个 Create 世界」只有方案 B 的截屏，而 B 没有 agent。**A 和「复用 Create 世界」是互斥的，这套技术栈下二者不可兼得。** 你方案 A 已经默认了 vanilla，技术上选对了；错在把它当默认前提而非「必须向用户显式确认的取舍」。用户的「本地 minecraft 已下好」+「接进 minecraft」字面上更指向他装的那个游戏，这一层不确认，交付物性质就变了。

3. **「她继续生存」的诚实口径——只有「bot 作为世界实体自主吃真食物、维持血量」算数，其余都是假。** 「需求数值循环 + 位置持久化」只是仪表盘动画，不满足「继续生存」。客观杀线给三条：① 全新出生后 **10 分钟内** bot 自主定位并吃下 ≥1 份真实食物，`bot.food` 实测上升；② 完整活过一轮昼夜（20 分钟），期间血量 ≥50%、无死亡、无溺水/坠落死亡；③ 重启复测：server+bot 重启后，位置 (x,y,z) 恢复到同一格内、血量/饥饿与存档一致、`her-state.json` 的需求/情绪正确重载。**关键风险在这里：全新 vanilla 世界没有现成食物源**，①极可能不达标（杀动物难、打树叶掉苹果概率低）。若①失败，只有两条路：预置食物/自定义出生环境（这会削弱「真实生存」的纯度，需说清），或诚实降级并承认「自主觅食未完成」。这是我给方案 A 判负的主因。

4. **prismarine-viewer 嵌 WebView2——可行，不是主要风险；真正的雷在版本对齐和端口接线。** WebView2 是 Chromium，WebGL 默认开，prismarine-viewer 的 first-person + 本地 ws（默认 3000 端口）架构成立，网页直接 `http://127.0.0.1:3000` 即可。真正会塌的点：① prismarine-viewer 的 minecraft-data/protocol 版本必须和 mineflayer 完全对齐，否则 chunk 解不出来（这是社区里最高频的失败）；② 别从 observatory 自带 HTTP 出 index.html 再跨源连 ws——跨源/JS bundle 来源都会咬人，应直接 iframe 或导航到 viewer 自己 serve 的页面。**降级到「bot 视角周期 PNG + 状态面板」是诚实的，不是假页面**：画面仍由真实 bot 渲染，只是不是 60fps 直播。保留为 B 计划，不要砍掉 3D。

5. **顺序——我不同意你的顺序。** 「自启动」先做没问题（独立、低风险）。但「持久化先做（纯 Rust、无 Minecraft 依赖、今天闭环）」是**幻觉闭环**：需求 3 的「存档的位置」= Minecraft 世界坐标，server 本身就免费持久化；而 2D sim 的序列化（位置/物件）与 bot 身体根本不互通，做了等于要重做两遍。「今天能闭环」的代价是闭环了一个会被丢弃的工件。正确顺序：① 自启动 launcher；② **spike**：vanilla server + mineflayer bot 进服 + 吃下食物 + 世界持久化 + `her-state.json`（这一步才真正验证需求 3 的真实身体）；③ prismarine-viewer 页面接入 observatory；④ 仅当 ② 失败才退回 2D 持久化或方案 C。把最硬、最可能塌的环节放最前面，而不是用无关工件制造进度。

**总评**：方向（A）是对的，且是三者中唯一「真做」的路线；但方案在**唯一承重的那句话（bot 真能自主觅食生存）上零验证**，并夹带了一个未向用户摊牌的 scope 替换（vanilla 顶替 Forge/Create），顺序还把丢路工作放在前面。这不符合「三件都要真做」的交付标准。判负，附带一个便宜的翻正路径：先跑 ② 的 spike 证明「吃下食物 + 跨重启位置一致」，拿到「vanilla vs Create」的用户签字，再把顺序改对——做到这三条即转 PASS。

VERDICT=FAIL