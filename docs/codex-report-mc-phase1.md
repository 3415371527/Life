逐条裁决（第二路对抗评审，不放水；代码已实际核对：项目根在 `D:\game\game\Life`，`src/minecraft_mind.rs`、`src/bin/mind_server.rs`、`minecraft/bot/her.js` 均存在且 `target/debug/mind_server.exe` 已编译）。

命题1：FAIL（映射正确，但“塑形可测”与“无硬编码”不成立）。

- 映射本身核对无误：`mind.rs` 常量 `RECOVER_VALENCE_FLOOR=-40`、`HOMEOSTASIS_HYSTERESIS_HIGH=10`，`decide` 的分支（v<-40→eat、v>10+20λ→explore、v<0→eat、否则 rest）+ 威胁<14→flee，与描述一致，6 条单测自洽。
- 杀线一：`risk_aversion` 在线上不可测。`mind_server.rs` 写死 `decide(&o, DEFAULT_RISK_AVERSION)`（=1.0），NDJSON 协议没有该字段——部署路径永远跑在 λ=1.0，“谨慎者不探索/冒险者探索”只存在于两条单测里，端到端推不进去。
- 杀线二：`has_food` 被解析但 `decide` 从不读取（饿且背包无食仍判 eat）；`curiosity` 算出来后不影响 goal（探索只由阈值决定，与好奇标量无关）——两个死字段。
- 硬编码残留：`decide` 本质仍是带魔法数（14.0 / -40 / 10 / 20）的四分支查表，硬编码只是从 JS 搬进 Rust，并未“靠心智”消除。

命题2：FAIL（半包无风险，但并发/超时/静默兜底是真问题）。

- 半包/粘包：两端处理正确——服务端 `read_line` 阻塞到 `\n`，客户端 `buf` 攒到 `\n` 再 `JSON.parse`；这是对的，不计错。
- 但：服务端 `handle` 无 per-connection 超时、`thread::spawn` 无上限；解析失败/缺字段时**静默返回** `{"goal":"rest",0,0,0}`，不报错——这是协议层的隐藏兜底；`risk_aversion` 根本不在线上。
- 结论：单 bot、1Hz 的最小演示够用；作为“七性承载”不够（性格字段缺失+错误被静默吞成 rest），HTTP/共享内存不是必须，但这两处必须修。

命题3：FAIL（“目标选择”由 Rust 出成立，但兜底与手段选择仍硬编码在 JS）。

- 承重杀线在“目标选择”这一层确实守住了：`decide()` 不再有 goal 分支，goal 来自 `mindRequest`。
- 但仍有硬编码兜底：`const goal = (resp && resp.goal) || 'rest'`——mind_server 挂掉/超时/解析失败时，bot 静默休息（饿死/遇敌也不动），这是 JS 侧的隐藏兜底。
- `case 'eat'` 里 `findEdible→hunt(最近动物)→scavenge(附近掉落)→wander` 是一段 JS 手段选择策略树，不是“原语”；“怎么吃”仍是硬编码在 JS。
- `mainLoop` 另有独立 JS 情绪公式（`Needs.valence/arousal/fear/curiosity`），其中 `fear` 只在 JS 算、Rust 不输出——情绪模型有两套。

命题4：FAIL（闭环只通一半，七性未全进 Rust，e2e 无佐证）。

- 逃命、探索由 Rust 驱动成立；进食只有 goal 由 Rust、手段由 JS；`rest` 只 `setActivity('rest','休息')` 打日志，无真实存活行为。
- `thirst/cold/fear` 未进入 `Observation/Response`，Rust 心智只覆盖 hunger/threat/valence/arousal/curiosity——七性只通了一半，不满足“七性×三方”的命题E口径。
- 关键：`_bot_test.log`/`_server_test.log` 只到“AYANE joined the game + viewer 启动”，没有任何 decide/mindRequest/flee/eat/explore 输出；`docs/codex-report-mc-phase1.md` 是空文件。所宣称的“端到端 IPC 实测三组输出”在盘上无佐证，按项目规则“编造数字/命令输出=作废”不得计入验收。

下一阶段排法（若补过）：先把 risk_aversion 与 threat/food 语义收进协议并去掉两处静默 rest 兜底，再补 thirst/cold 进 Observation；然后把 her.js `case 'eat'` 的手段树收敛成 Rust 返回的“手段建议”或明确宣称为执行原语；最后才做 Know 层游戏常识与通用操作接口。当前 Phase 1 未达到命题E 最小闭环验收。

VERDICT=FAIL