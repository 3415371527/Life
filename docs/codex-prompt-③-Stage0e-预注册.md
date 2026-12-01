你是对抗评审（第二路）。只审 Stage 0e 预注册 v1.0 是否可开工；不放水。末行 `VERDICT=PASS/FAIL`。

背景：Stage 0d D1/D2 诊断（你已看过）——组织可见性仅 1.06%（身体近乎盲）、obs58 无 ego 位置（克隆 93% 标签准确率但 rollout −0.90）、C1 也 FAIL。Stage 0e 不是调 Stage 0d 的 cue/网格/冻结点，而是**仪器修复 + 正式**：

`docs/PREREGISTRATION-③-Stage0e-存活身体与自定位.md`
- **世界只改组织基流**：`F_tissue = baseline(0.5/格) + patch_field + cue_field`；forager 能量仍只来自斑块盘，baseline 只喂组织。其余（T/L/r/σ/cue_x/c_move/c_cap/E0/时序/RNG/基板）全沿用 Stage 0d v1.1。
- **观测 58→60**：加 ego_x/64、ego_y/64；cue 仍 x-only，ego 不直接给 y。
- **可见性门 K0**：oracle rollout 目标窗 12×12 alive 比例池化均值 ≥0.20；alive 漂移<15%；不过⇒Stage 0e 作废。
- **Stage 0e-I 仪器**：C1（512 维 ridge，仅报告）+ oracle 克隆（60 维、C2 同拓扑 60→8→8→5、三偏置、605 实值、BPTT lr0.01/epoch50/trunc50/restart3）；基本门 clone>R=max(NoAction,CueAR1)+ε₂、ε₂=max(0.10|mean R|,0.05)、signflip_p<0.0125；**且训练准确率≥0.80、rollout≥NoAction**；不过⇒作废，不跑正式。
- **Stage 0e-II 正式**：C2 60→8→8→5、605 符号/160B、2-bit/突变/进化超参同 Stage 0d；body-ablated C2（组织只 baseline+patch）进 9 臂 max；train 601–612/test 501–512；Step1/Step2/attribution；B12/B1/B5/B4 同 Stage 0d；C1 作 B5 诊断器。
- 杀线 K0–K4；诚实先验：baseline 可能让场更均匀、patch/cue 信号变弱；克隆过≠C2 过；K1 不过=B4/B5 未决，不写 B4。
- 不调 Stage 0d；正式跑后不改。

请只审：
1. **划界**：baseline/ego/可见性门是「仪器修复」还是「为过而调任务」？请给判据；若越线，怎么改才算仪器修复？
2. baseline=0.5/格 是否足以救活组织且不扭曲 patch/cue 信号？可见性门 ≥0.20 是否合理（会不会仍盲或太松）？
3. 60 维（加 ego）是否最小够用？ego 是否泄漏身体 y？C1 仅报告是否够？
4. 605 符号/160B/线性 305 算术；Stage 0e-I 的克隆门（基本门+准确率+rollout）是否足以判「仪器可学」？
5. K0–K4/B12/B1/B5/B4 是否闭合？C1 在 Stage 0e 实现后是否重跑 D1？
6. 若 PASS，第一条实现做什么；若 FAIL，只列承重阻塞。

逐条结论 + 承重杀线，末行 VERDICT。
