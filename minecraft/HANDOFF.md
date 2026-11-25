# AYANE 接进 Minecraft · 交接文档（2026-11-24）

> 写给下一个接手的人。这份记录「她」怎么从 2D 生态换身体到真 Minecraft、怎么跑、怎么自启动、还剩什么。

## 一、一句话

「她」现在有一个 **Minecraft 身体**：一个 mineflayer bot（名字 AYANE）连进本地 vanilla 1.20.1
服务器，把她的需求（饿/渴/冷）映射成真实 Minecraft 动作（吃真食物、靠近水、夜里逃跑），情绪从
真实处境实时算。观测站（observatory.exe）新增一个页面 `minecraft/index.html`，里面是第一人称
3D 画面 + 她的实时状态面板。观测站开机自启动，启动后她从存档位置继续活。

## 二、目录结构

| 路径 | 职责 |
|---|---|
| `D:\game\game\Life\minecraft\server\` | vanilla 1.20.1 服务器（server.jar + world + server.properties） |
| `D:\game\game\Life\minecraft\bot\her.js` | 她的 Minecraft 身体（mineflayer bot + 需求/情绪 + 觅食/逃跑 + 落盘） |
| `D:\game\game\Life\minecraft\bot\her-state.json` | 需求/情绪存档（跨重启续命） |
| `D:\game\game\Life\minecraft\bot\node_modules\` | mineflayer + prismarine-viewer 依赖 |
| `D:\game\game\Life\minecraft\node\node-v24.21.0-win-x64\` | 自带 Node 24（含 npm） |
| `D:\game\game\Life\web\minecraft\index.html` | 观测站新页面（第一人称画面 + 状态面板） |
| `D:\game\game\Life\web\minecraft\state.json` | bot 每 3 秒写的实时状态（页面轮询它） |
| `D:\game\game\Life\boot-her.cmd` | 自启动启动器（起服务器 → 观测站 → bot 守护循环） |
| `D:\game\game\Life\boot-her.vbs` | 静默拉起上面的 cmd（注册表 Run 键指向它） |
| `D:\game\game\Life\启动她.cmd` | 用户手动双击入口（同 boot-her.cmd） |

## 三、怎么跑

- **手动**：双击 `D:\game\game\Life\启动她.cmd`（或 `boot-her.cmd`）。
- **开机自启动**：已写入注册表 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`
  的 `CyberLife-AYANE` = `wscript.exe "D:\game\game\Life\boot-her.vbs"`。
  删除自启动：`reg delete HKCU\...\Run /v CyberLife-AYANE /f`。
- 服务器监听 127.0.0.1:25565；第一人称画面 127.0.0.1:3007；观测站 127.0.0.1:17321。

## 四、关键实现

1. **她的身体** `her.js`：需求模型（hunger/thirst/cold 缓慢上升）从 2D sim 语义迁移过来；
   决策循环每秒一次：附近有敌对怪→逃命（最高优先）→饿→吃/猎→渴→找水→夜→保持移动。
2. **真耦合**：情绪从真实处境算——敌人近→恐惧↑唤醒↑，吃到→效价↑，夜里→冷↑恐惧↑。
3. **存档续命（三层）**：
   - 服务器世界自动存她的**位置/背包/血量**（playerdata）；
   - `her-state.json` 存她的**需求/情绪/吃了几次**，bot 每 3 秒写、启动读；
   - 2D 生命舱的 sim 也加了存档（见 web/desktop 的改动）。
4. **页面** `web/minecraft/index.html`：iframe 嵌 `http://127.0.0.1:3007/`（第一人称 3D）+ 轮询
   `state.json` 渲染状态面板；主页面 `ds/index.html` 顶栏加了「⛏ Minecraft 身体」入口。

## 五、关键坑（接手必看）

1. **版本选择**：用户的 HMCL Minecraft 是原版 **26.3**（`E:\soft\minecraft hmcl`），但 mineflayer 生态
   最高只支持到 26.1，所以 bot 用 **vanilla 1.20.1 服务器**（最稳、协议 763）。这是诚实的版本取舍。
2. **canvas 原生模块装不上**（要 Python+VS 编译）。prismarine-viewer 用它只做两件事：玩家名字标签
   （`entities.js`）、纹理图集（`atlas.js`，仅 headless 模式用）。**已 patch `entities.js`** 用纯色
   sprite 替代文字标签，3D 画面正常。若重装依赖覆盖了 patch，要重新打。
3. **`mineflayerViewer` 是函数不是构造函数**：`mineflayerViewer(bot, { port: 3007, firstPerson: true })`，
   别加 `new`。
4. **服务器要跑在 server 目录里**（否则 world 写到别处）：启动器用 `start /D "%SRV%"` 设了 cwd。
5. **npm cache**：环境变量 `npm_config_cache=D:\AiMiss\cache\npm` 不可写，装依赖要加
   `--cache=D:/game/game/Life/minecraft/bot/.npm-cache`。
6. **Java**：服务器用 `%APPDATA%\.minecraft\runtime\java-runtime-beta\bin\java.exe`（Java 17）。
   用户的 26.3 客户端要 Java 25（`E:\soft\jdk25`），但 bot 不需要客户端。

## 六、诚实边界（重要）

- **她是真世界里的真实体**：位置/血量/饱食/死亡都由 vanilla 服务器真实结算，不是画面动画。
- **「吃真食物」未闭环到数字杀线**：猎食（打猪/牛/鸡捡肉吃）代码已接线，但出生点附近**没有被动动物**
  （`checkmobs.js` 实测 80 格内无猪牛羊鸡），所以「10 分钟内自己吃到食物」这条杀线在本世界达不到。
  要么等动物自然刷到附近、要么预置食物（削弱「真生存」纯度），如实标注。
- **夜晚生存是硬问题**：徒手 bot 在 vanilla 夜晚会被僵尸/苦力怕/蜘蛛打死（服务器日志可见她反复死亡后
  重生）。已加「逃跑」逻辑（敌 14 格内→反向跑），死亡频率下降但**不能保证满血活过整夜**。真实玩家
  靠床/火把/护甲，bot 现在没有。这是当前最大的诚实边界。
- **位置/需求确实续命**：重启后 server 恢复她的坐标/背包/血量，her-state.json 恢复需求/情绪。

## 七、下一步候选

1. **守夜**：给她造床（3 羊毛+3 木板）夜里睡觉跳夜；或柱子上天（搭 3 格高，怪够不着）；或给她
   火把/护甲。这是把「真生存」从「会死但能续」升到「能活过夜」的关键。
2. **觅食闭环**：预置食物（诚实标注）或把出生点挪到有村庄/动物的种子，跑通「打猎→吃肉→饱食↑」杀线。
3. **LLM 对话接 Minecraft 状态**：把她的真实处境（看见什么怪、血多少、饿不饿）喂进 observatory 的
   `/api/chat`，让她按 Minecraft 身体说话。
4. **2D sim 与 Minecraft 身体打通**：现在两套身体并存（2D 生命舱 + Minecraft），可让 Minecraft 身体
   成为唯一身体、2D 变成俯瞰投影。
