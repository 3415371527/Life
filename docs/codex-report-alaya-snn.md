评测说明：本轮按你贴出的核心代码与命题中自述的周边事实（mind 安全门、断言文本、接线）做裁决；沙箱 shell 进程创建失败（orchestrator_helper 退出码 1），OpenSpace 读取仓库超时，未能独立回读全仓，故以给定片段为唯一依据。

命题A — FAIL
承重杀线：`tag = (e.valence/100).clamp(-1,1)` 是**上下文/当次效价**，且与键控桶共用同一个 `e.valence`；标签不含动作、也不含后果（下一效价/死亡）。因此在同一桶内，Eat/Rest/Explore 三个种子收到**同一个标签**，EMA 收敛后三值相同，`bias` 无法区分“哪一动作导致哪一后果”。§3 要求的是“动作→效价后果”的价签统计，这里学到的只是“当前效价≈自身”的恒等式，且死亡后果完全无法编码（代码只读 `e.valence`，无 death 信号）。正确写法：`Episode` 应携带 (上下文效价, 动作, 后果效价/死亡)，桶键用上下文效价，`tag` 用**后果**（归一化后果效价，死亡取最强负标签）。

命题B — FAIL
承重杀线：断言2 的基线前提被能量安全门否决——valence<0 时 Explore 的 epistemic 项恒为零，野生本就 `P(Explore|valence<0)=0`，不存在“显著低于 0”的可测空间，断言恒退化。判据必须改：把测试区挪到 **valence≥0**（负 Explore 种子 → 子代选 Explore 显著低于野生），安全门不覆盖此区，故不破坏；或改测不受门锁死的动作（负 Eat 种子 → 子代在 valence<0 下 Eat 比例下降）。接线前提：bias 只能作为动作先验加进 `act_by_free_energy` 的动作分，且安全门仍是**最后硬约束**（valence<0 时对 Explore 一票否决，bias 不得“复活”该动作）。

命题C — FAIL
承重杀线：LIF 实现本身基本正确（离散漏积分 `v=(1-τ_leak)v+current`、过阈复位、不应期置 0 并返 None），但**“不应期内不发”未被任何断言锁定**。`fires_above_threshold_and_resets` 锁的是发放后 `v=0`（复位），不是“随后 `refractory` 个步内即使超阈电流也连续返 None”这一独立不变量；率码、时间码、复位三性质被锁，不应期性质漏测。需补一条：发放后施加超阈电流，断言连续 `refractory` 步返 `None` 且 `v==0`，随后才可再次发放。附带一提：`tau_leak` 须约束在 [0,1]，否则积分发散/振荡，文档需注明这是“每步泄漏分数”而非时间常数。

命题D — PASS
承重杀线：方向正确——alaya 挂 `HeritableOrganism` 且在 `reproduce` 传熏习后副本，正是断言1（可遗传性）的承重条件；SNN 挂 `coupling` 走反应环、`use_snn` 默认关，零侵入。bias 应接 **`act_by_free_energy`** 而非 `derive_goal`：种子按 `(效价桶, 动作)` 键控，是动作级“习惯先验”（habit prior），应加进动作分；`derive_goal` 是目标/偏好层，与动作键控的数据结构不匹配。注意注入顺序：先验加到动作分后，安全门仍须作为最后的可用性硬约束。

VERDICT=FAIL