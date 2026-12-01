你是对抗评审（第二路）。只审 Stage 0b 预注册 v1.3 是否修掉你 v1.2 FAIL 的承重（cue-AR1 窗口外停导致结构性输贪心/可学门空集；pilot 世界/RNG 复用未钉）。不放水。末行 `VERDICT=PASS/FAIL`。

v1.3 已改 `docs/PREREGISTRATION-③-Stage0b-短命斑块拦截.md`：

1. **fair cue-AR1**：窗口内 ÷n 更新 `q̂_t=(1/n_t)Σq_j`；**窗口外保持最后 q̂，继续朝其移动直到到达（≤1 停）**；从未见 cue→停；已在目标→停。删除 v1.2 的「窗口外停」——后者把手脚捆在 20 tick，结构性输给 40 tick 的贪心。现在 cue-AR1 与贪心共享 20+40 tick 移动预算。
2. **pilot 世界/RNG**：15 episodes = 5 seeds ×3；**每 episode 独立 `ep_seed=s*100+ep` 生成独立斑块表 + cue RNG；不复用同一世界**。
3. **第 5 条件**：`max(mean(贪心), mean(cue-AR1)) > 0`（**max-of-means**，不是 per-episode max）。
4. 贪心/oracle/cue-AR1 已在目标（dx=dy=0）→停；主导轴统一。
5. §9 先验改为「fair cue-AR1 与贪心共享预算；pilot 将决定双门是否可达；若 18 点全灭则 VOID」；删除旧的「37 vs 87」预测。

请只审：
1. fair cue-AR1（窗口外继续到目标）是否公平、唯一可执行？是否真的消除「结构性输贪心」？还是仍会输（例如 cue 目标带噪导致到达偏差，贪心在活跃期 40 tick 内更准）？
2. 独立 ep_seed 是否解决世界复用/统计独立？15 episodes 的池化中位/均值是否仍唯一？
3. 第 5 条件 max-of-means 是否唯一？与正式 best-control 的语义是否一致？
4. 还有承重阻塞吗？若 PASS，第一条实现做什么；若 FAIL，只列承重阻塞。

逐条结论 + 承重杀线，末行 VERDICT。
