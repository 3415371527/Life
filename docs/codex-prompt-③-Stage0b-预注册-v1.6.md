你是对抗评审（第二路）。只审 Stage 0b 预注册 v1.6 是否修掉你 v1.5 FAIL 的唯一承重（SplitMix64 构造器未钉）。不放水。末行 `VERDICT=PASS/FAIL`。

v1.6 已改 `docs/PREREGISTRATION-③-Stage0b-短命斑块拦截.md` §1.1：

- **SplitMix64 构造器**：`new(seed): state = seed.wrapping_add(0x9E3779B97F4A7C15)`（与仓库旧实现一致；不是 state=seed）；每次 next()：`state += 0x9E3779B97F4A7C15`；z=mix(state)；`next()=(z>>11)/2^53`。
- rngP/rngC/rngR 三流构造均按此执行。
- 其余（斑块位置先 x 后 y、cue Box-Muller cos/每轴两抽/σ=3、随机 floor(5u)、三流独立、ep_seed 一一对应）不变。

请只审：
1. 构造器是否已唯一、与仓库实现一致？三流首抽现在是否可由本文唯一重算？
2. 还有承重阻塞吗？若 PASS，第一条实现做什么；若 FAIL，只列承重阻塞。

逐条结论 + 承重杀线，末行 VERDICT。
