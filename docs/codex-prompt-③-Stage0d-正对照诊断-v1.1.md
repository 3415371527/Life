你是对抗评审（第二路）。只审 Stage 0d 正对照诊断 v1.1 是否修掉你 v1.0 FAIL 的六条承重。不放水。末行 `VERDICT=PASS/FAIL`。

v1.1 已改 `docs/PREREGISTRATION-③-Stage0d-正对照诊断.md`：

1. **统一双判据**：所有通过线 = paired exact sign-flip（12 对，one-sided α=0.025）+ mean>ε；ε 冻结官方 0.0847（锚 Greedy train 0.8472）；不允许单一均值门判过。
2. **D2 恢复 C2 同拓扑**：58→8 tanh、8→8 递推、8→5、双偏置 b1+b2、隐态、589 实值参数；实值+SGD（lr0.01/epoch50/trunc50/restart3）代替 2-bit+进化；轨迹=train oracle/greedy rollout。参考 R=per-seed max(NoAction,CueAR1)，ε₂=max(0.10|mean R|,0.05)；通过线=克隆>R+ε₂ 且 p<0.025。**第二层归因门**：克隆 test ≥0.8×oracle train 均值才许写「2-bit/进化是瓶颈」。
3. **D3 量化前置门**：先跑量化克隆定点 rollout；前置门=量化克隆 train ≥ 非量化−20% 且 >NoAction；不过⇒「2-bit 表征/刻度是瓶颈」，不解释搜索。warm-start 复用 evo seed 0xA002 + train 601–603；「解丢失」=final-best < 克隆初始 fitness。
4. **8 宫格**：C1×克隆 四格逐条解释（过/过⇒表征/搜索；过/不过⇒512→58 压缩通道；不过/过⇒线性读出限制；不过/不过⇒B4/B5 未决，不写 B4）。
5. **错标签已改**：C1 不过⇒「不足以支持 B5，B4/B5 未决」；C1 过⇒「B4 侧在本仪器下被否定，失败定位仪器侧，环节按 D2/D3」；克隆过⇒只写「观测+该实值架构可学」，第二层门后才写 2-bit/进化。
6. **9 处漂移/口径**：alive 13→12 只影响 obs51 臂；E/E0 恒等；ThresholdOff 未跑；C1 标准化新增；C1 快照 1 tick 滞后；D1/D2 轨迹源；D2 超参/D4 evo seed；501–512 Holm；harness diff 仅 alive+新臂。
7. 反炼狱：不新增种子，沿用 601–612/501–512；只解释地板效应；不调 Stage 0d；Stage 0e 新预注册。
8. 禁词表：身体无用/组织无信息/身体不能补 y/B4 成立/B5 不成立/证明/归因干净/官方结果作废。

请只审：
1. 六条承重是否逐条修掉？还有残留吗？
2. D2 的 C2 同拓扑 + BPTT 超参 + 第二层门 0.8×oracle 是否可实现、合理？
3. D3 的量化前置门/warm-start/evo seed/解丢失判据是否够？
4. 8 宫格/错标签/漂移/Holm 是否齐、一致？
5. 还有承重阻塞吗？若 PASS，第一条诊断实现做什么；若 FAIL，只列承重阻塞。

逐条结论 + 承重杀线，末行 VERDICT。
