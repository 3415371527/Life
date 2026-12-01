你是对抗评审（第二路）。只审 Stage 0b 预注册 v1.4 是否修掉你 v1.3 FAIL 的承重（随机臂动作 RNG 未钉）。不放水。末行 `VERDICT=PASS/FAIL`。

v1.4 已改 `docs/PREREGISTRATION-③-Stage0b-短命斑块拦截.md`：

- **RNG 流逐字钉死**：ep_seed=s*100+ep；斑块表 `SplitMix64(ep_seed ^ 0xF00D)`；cue 噪声 `SplitMix64(ep_seed ^ 0xBEEF)`；**随机臂动作 `SplitMix64(ep_seed ^ 0x5EED)`，每 tick 抽 `u=rng.next()`，动作=`floor(5u)`∈{0停,1上,2下,3左,4右}，抽序固定**。
- 贪心/oracle/cue-AR1 在给定世界下完全确定；随机臂是唯一随机策略，其 RNG 与斑块/cue 流独立。
- §9「20+40 tick 预算」措辞改为「窗口外继续走到达，无 40 tick 上限」。
- 其余 v1.3 内容不变（fair cue-AR1 ÷n/窗口外继续、ep_seed 独立、max-of-means、第 5 条件、主导轴/平局、Δ_patch、C1、正式统计）。

请只审：
1. 随机臂 RNG/抽序/动作映射是否已唯一可复现？与斑块/cue RNG 是否独立、与 ep_seed 是否一一对应？
2. 条件 1 的随机池化中位现在是否完全确定？
3. 还有其他承重阻塞吗？若 PASS，第一条实现做什么；若 FAIL，只列承重阻塞。

逐条结论 + 承重杀线，末行 VERDICT。
