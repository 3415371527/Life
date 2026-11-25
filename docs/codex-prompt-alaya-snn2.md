你是对抗评审（第二路）。不放水。逐条结论，末行 VERDICT=PASS/FAIL。

背景：上一轮你审 alaya + snn 模块给了 FAIL，三条承重：
A 价签用「当次效价」非「后果」；B 断言2 被能量安全门否决；C SNN 漏「不应期内不发」测试 + tau_leak 未约束。
本轮三条已修 + 接线，请终审。

修法（贴关键源码）：

A（价签=后果）：
- `Episode` 加 `next_valence: f64`（动作后的后果效价）；`coupling.step` 的 remember 用 `next_valence = soma.energy() - HOMEOSTATIC_SETPOINT`。
- `perfume` 桶键用 `e.valence`（上下文），价签用 `(e.next_valence/100).clamp(-1,1)`（后果，死亡=最强负标签）。
- 测试 `bias_reflects_perfumed_association` 补了「同一桶内 Eat（后果0）与 Explore（后果-100）价签可区分」这条。

B（断言2 挪到盈余区 + bias 接 act_by_free_energy）：
- `Mind` 加 `alaya: AlayaVijnana`，`remember` 里 `self.alaya.perfume(&episode)`。
- `expected_free_energy` 末尾加 `- self.alaya.bias(valence, action) * ALAYA_SCALE`（ALAYA_SCALE=100，强先验能压过新鲜脑子的高认识论价值~58）。
- 安全门仍在：`epistemic` 只在 `action==Explore && valence>=0` 非零，bias 不复活被锁死的动作。
- 测试 `alaya_seed_biases_offspring_behavior`（在 valence=20 盈余区：野生选 Explore，子代被熏习后的 alaya 偏置远离 Explore）+ `alaya_ablation_erases_cross_life_bias`（冻结 alaya 无差异）。

C（SNN 补测试 + 约束）：
- `LifNeuron::new` 里 `tau_leak.clamp(0,1)`；补 `refractory_blocks_firing`（发放后连续 refractory 步返 None 且 v==0）。

D（接线）：
- alaya 挂 Mind（remember 熏习 + act_by_free_energy 用 bias），随 `mind.clone()` 跨代继承。
- SNN 挂 coupling：`use_snn: bool`（默认 false），`snn_encode(valence)` = 效价→电流→LIF→发放率还原幅度；测试 `snn_encoding_path_regulates`（use_snn=true 仍存活稳态调控）。

全仓 192 测试 0 失败 + 1 ignored bench。

逐条裁决（PASS/FAIL）：
1. A 的「价签=后果」是否已正确？`next_valence` 作为后果、死亡用 -100 编码，是否够？还是需要显式 death 信号？
2. B 的接线是否已让断言2 可测且不破坏安全门？ALAYA_SCALE=100 是否合理（会不会 alaya 先验过大、盖过一切）？
3. C 是否已补干净？
4. D 的 SNN 接线（snn_encode 率码还原幅度）是否诚实？还是「编码-解码」是摆设、没体现时间码？

末行 VERDICT=PASS/FAIL。
