逐条裁决：

1. ③ 双情绪模型 —— **FAIL**。
已修部分属实：`mainLoop` 里每 tick 重算的 valence/arousal/fear/curiosity 四公式块已删；泡水块只剩 `Needs.cold += 0.01`，`fear += 0.02` 已删；`decide()` 里 `Needs.* = resp.*` 已由 Rust 出。
未净：her.js 的 `eat()` 里仍有一处 JS 直写情绪 [her.js:221](D:/game/game/Life/minecraft/bot/her.js:221) `Needs.valence = Math.min(1, Needs.valence + 0.5)`。这跟「情绪统一只由 Rust 心智出，JS 不另算」（her.js:428、her.js:333）自相矛盾。虽下一 tick 会被 Rust 覆盖，但「单一来源 = Rust」没有成立，双情绪模型未除净。

2. ② 诚实改口 —— **FAIL**。
已修属实：[minecraft_mind.rs:4](D:/game/game/Life/src/minecraft_mind.rs:4) 模块 doc 与 `decide` doc 已明确写「**无状态情感反射 + 性格塑形**，不是完整 FEP 心智」；`decide()` 确实只 `use crate::mind::{HOMEOSTASIS_HYSTERESIS_HIGH, RECOVER_VALENCE_FLOOR}`，不建 `Mind` 实例、不跑 `derive_goal`/`act_by_free_energy`，代码与口径一致。
未净：「非硬编码/由心智驱动」的过度宣称没删干净——[her.js:305](D:/game/game/Life/minecraft/bot/her.js:305) 仍写「决策：由 Rust 心智驱动（非硬编码分支）」，her.js:281 仍称「Rust 心智」。而 Rust 侧 `decide()` 恰恰是硬编码阈值分支、且自认不是心智，新旧口径直接打架。
唯一判定：**不需要**真用 `Mind::derive_goal`/`act_by_free_energy`（完整 FEP 心智是后续阶段，诚实改口方向正确）；但改口必须全仓一致，JS 侧标签也得同步改成「无状态情感反射」口径。现在没做到，不过关。

3. 承重杀线 —— **未补净，不能翻 PASS**。两条都留有尾巴：her.js:221（JS 写 valence）、her.js:305/281（旧过度宣称残留）。补充：`mind-e2e.log` 确有 5 组（goal+情绪均由 Rust 出）属实；「全仓 201 测试 0 失败」与 `node --check` 我在只读环境无法复跑，不采信为放行依据，但也不影响以上两处代码级裁决。

VERDICT=FAIL