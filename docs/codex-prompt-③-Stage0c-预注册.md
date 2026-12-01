你是对抗评审（第二路）。只审 Stage 0c 预注册 v1.0 是否可开工；不放水。末行 `VERDICT=PASS/FAIL`。

背景：Stage 0b v1.8 被你判 FAIL——20-tick cue-AR1 与 oracle 差 ≤0.021 < ε 地板 0.05，身体余量不可测；把 cue-AR1 移出主判据会架空纲领 v4 §3.7/§4.1。Stage 0c 只改 cue-only 主对照的记忆：

`docs/PREREGISTRATION-③-Stage0c-弱cue拦截.md`
- 世界/基板/能量/观测/控制器/统计/§1.1 数值转换/RNG 全部沿用 Stage 0b v1.6/v1.8 的冻结规格。
- **cue-AR1(memoryless，主对照)**：每 tick 只用当前 q_t（n_t=1，不平滑）；窗口内追 q_t；窗口外保持最后 q_t 继续走到达（≤1 停）；主导轴/平局/±32 同 Stage 0b §5。
- **cue-AR1(20-tick，强参照)**：Stage 0b 的 ÷n 20-tick 平均；仅报告，不进 Step1 max。
- **Step1 max = 七臂（含 cue-AR1(memoryless)）**：{memoryless cue, 贪心, 无行动, 随机, 线性-无cue, 随机重连-无cue, 统计场-无cue, shuffle-无cue}；C2 > max+ε；ε=max(0.10|m|,0.05)；exact sign-flip n=12。
- **pilot 7 条件**（字典序第一）：随机中位∈[125,175]；oracle 15/15=300；gate(贪心,oracle,.20,.10)；gate(贪心,memoryless cue,.10,.05)；max(贪心,memoryless)>0；max(贪心,无行动,随机)>0；**oracle−memoryless cue ≥ max(0.10|memoryless cue|,0.05)**。全灭⇒VOID。
- 正式门：max(七臂 train)>0 且 oracle>max+ε；失败按字典序回退下一点，全失败才作废。
- 理由：身体的可测增量是时间积分/记忆；对照若也做 20-tick 平滑，只能测「动力学变换 vs 同平滑」，身体增量不可测；无记忆下界 + 20-tick 强参照才公平。

请只审：
1. memoryless 主对照 + 20-tick 强参照的拆分是否让身体增量可测、且 cue-AR1 在 Step1 max（不违反纲领硬滤器）？
2. 第 7 条件 oracle−cue ≥ ε 是否保证余量可测？会不会与随机中位/oracle 全 300 空集？pilot 网格是否需要先验重推（无记忆 cue 的捕获远低于 20-tick，oracle−cue 会大，但 cue 可能经常追错、5/6 条件失败）？
3. 其他规格沿用 Stage 0b v1.6/v1.8，是否有未携带的承重修正（特别是 v1.8 的 cue-ablated/非预测集、文本一致）？
4. 若 PASS，正式实现第一条做什么；若 FAIL，只列承重阻塞。

逐条结论 + 承重杀线，末行 VERDICT。
