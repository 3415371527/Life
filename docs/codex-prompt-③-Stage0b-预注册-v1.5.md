你是对抗评审（第二路）。只审 Stage 0b 预注册 v1.5 是否修掉你 v1.4 FAIL 的三处数值转换（next() 域、斑块 uint64→格、cue uint64→N(0,3²)）。不放水。末行 `VERDICT=PASS/FAIL`。

v1.5 已加 `docs/PREREGISTRATION-③-Stage0b-短命斑块拦截.md` §1.1 **数值转换（冻结，逐字）**：

- **SplitMix64**：`state += 0x9E3779B97F4A7C15; z=state; z=(z^(z>>30))*0xBF58476D1CE4E5B9; z=(z^(z>>27))*0x94D049BB133111EB; z^=z>>31; next()=(z>>11) as f64/(1u64<<53) as f64 ∈[0,1)`。
- **斑块**：k=0..2，`px=((rngP.next()*64.0) as usize)%64`、`py=((rngP.next()*64.0) as usize)%64`（先 px 后 py；rngP=SplitMix64(ep_seed^0xF00D)）。
- **cue**：每 tick 每轴 `u1=max(rngC.next(),1e-12); u2=rngC.next(); z=(-2ln u1).sqrt()*cos(2π u2); q_axis=p_axis+3.0*z`（先 x 后 y，每轴两次 next；rngC=SplitMix64(ep_seed^0xBEEF)）。
- **随机动作**：`u=rngR.next(); a=((5.0*u) as usize).min(4)`（rngR=SplitMix64(ep_seed^0x5EED)）。

请只审：
1. 三处转换是否已唯一可复现、无剩余读法？SplitMix64/next()/Box-Muller/位置/动作的抽序与常数是否与仓库旧实现一致（`metabolic_capacity_nl.rs` / `metabolic_cap_dose.rs` 的 SplitMix64 与 gauss）？
2. 条件 1/2/4 的 pilot 数值现在是否可由本文唯一重算？
3. 还有其他承重阻塞吗？若 PASS，第一条实现做什么；若 FAIL，只列承重阻塞。

逐条结论 + 承重杀线，末行 VERDICT。
