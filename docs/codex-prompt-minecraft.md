你是对抗评审（第二路）。不放水。逐条结论，末行 `VERDICT=PASS/FAIL`。

# 背景

「赛博生命体观测站」是 D:\game\game\Life\web\desktop 下的 Rust 桌面应用（wry+tao+WebView2，内置 HTTP 服务，根目录=web/）。它把「她」——一个会饿会渴会冷、有情绪（效价/唤醒/恐惧/好奇）、会用 LLM 按真实状态说话的赛博生命体——渲染进一个观测站仪表盘。当前「她」的身体是 `src/sim.rs` 里的一个 2D 生态（食物/水/石头/树/光，10Hz 推进，需求→动作规则），不是真 3D。

用户的新需求（三件，都要真做，不能是糊弄的假页面）：
1. 在 observatory.exe 里新增一个页面，内容是「她接进 Minecraft 的游戏画面」。
2. 观测站开机自启动。
3. 启动后她紧接着「存档的位置」继续生存（状态持久化）。

# 本地事实（我已核实）

- 本地已装 Minecraft Java 1.20.1 **Forge** 客户端（PCL 启动器，`D:\pcl\.minecraft`），modpack「最小的机械动力」含 Create 0.5.1 / Farmer's Delight / JEI / Storage Drawers 等；世界存档「新的世界」在 `...\versions\最小的机械动力\saves\新的世界\`（level.dat 有 region 数据）。
- 有 Java 17（launcher 自带 runtime，路径在 %APPDATA%\.minecraft\runtime\java-runtime-beta）；有 Node 24（无 npm，需补）；npm registry 与 Mojang manifest 均可访问（已下载 vanilla 1.20.1 server.jar，48MB，Java 17）。
- 现有 2D sim 每次启动都是 `Sim::new(seed)` 从零开始，**没有任何存档/读档**；「她」的状态（位置/能量/饿/渴/冷/情绪/物件位置）只存在内存。

# 我的方案（候选）

**方案 A（我倾向）：Mineflayer bot + 本地 vanilla 1.20.1 服务器 + prismarine-viewer 第一人称 3D 画面**
- 起一个本地 vanilla 1.20.1 server（127.0.0.1:25565），世界持久化（位置/血量/物品自动存）。
- 用 mineflayer 写一个 bot 当她的新身体：把她现有需求模型（饿→找食物吃、渴→找水、冷/夜→找光/庇护）映射成真实 Minecraft 动作（寻路到食物、挖/采、吃、躲避坠落/溺水/怪物）。她是真实世界里的真实玩家实体。
- 新页面 `web/minecraft/index.html` 用 prismarine-viewer 渲染 bot 的第一人称 3D 画面 + 她实时状态面板。
- 她的「需求/情绪」另存 JSON（`her-state.json`），启动时读；位置/血量由 server 世界自动持久化 → 满足「存档续命」。
- 开机自启动：Windows 启动项 → 一个 launcher 脚本依次起 server → bot → observatory.exe。

**方案 B：截屏现有 modded Create 客户端窗口，stream 进新页面**
- 显示「真的」那个 Create 世界的画面，但她不是 agent（无法自主觅食生存），只是视频流；「她生存」是假的。天花板低。

**方案 C：2D 地图渲染（Overviewer/Dynmap 风格俯瞰）+ 把她现有 2D sim 坐标映射到地图上**
- 可做，但她不是真在 Minecraft 里，是「把 2D 生命体画在 Minecraft 地图上」。天花板最低。

# 逐条要你裁决的问题

1. 方案 A 是不是三者中「最高上限 + 最贴近真实生命 + 真耦合 + 可实现」？还是你认为 A 里哪个环节（mineflayer 对 vanilla 1.20.1 的兼容性 / prismarine-viewer 的 WebView2 里能不能跑 / 需求→Minecraft 动作的映射）会塌、导致 A 实际不可实现？
2. 「复用现有 Forge Create 世界」vs「新建 vanilla 世界」怎么选？Forge 服务器要装 Create 全家桶、易崩；vanilla 服务器干净但换了个世界。哪个更贴用户「本地 minecraft 已下好」的意图？（用户没明说要沿用 Create 世界，只说「接进 minecraft」「存档的位置继续生存」。）
3. 「她继续生存」的诚实口径：A 里「生存」= mineflayer bot 真的在 world 里自主觅食（吃真实食物、维持血量），还是只要「需求数值循环 + 位置持久化」就算？给出杀线（可客观验证的数字：比如 bot 在 N 分钟内自己找到并吃下食物、血量不掉、跨重启位置/需求一致）。
4. prismarine-viewer 是第一人称 3D 且要 websocket 服务，嵌进 wry WebView2 的可行性风险在哪？如果塌，降级到「周期截图（bot 视角渲染 PNG）+ 状态面板」是不是可接受的诚实降级口径，还是该砍掉 3D 画面？
5. 这个三件套（新页面 + 自启动 + 持久化）的最短可验证闭环是什么顺序？（我的判断：先持久化+自启动（纯 Rust 侧，无 Minecraft 依赖，今天就能闭环），再 Minecraft bot + 画面。）你同意吗，还是有更优顺序？

末行 `VERDICT=PASS/FAIL`
