你是对抗评审（第二路）。不放水。逐条结论，末行 VERDICT=PASS/FAIL。

背景：项目「life」路线图第 46 步（阿莱耶识）与第 48 步（LIF SNN），规格见 PROJECT-DEFINITION §3/§4.1。
本轮落地了两个**自包含模块**（未接线），请审模块本身 + 接线设计。

已实现（贴核心）：

```rust
// alaya.rs —— 藏识底质
pub struct AlayaVijnana { pub seeds: [f64; 24], pub perfuming_rate: f64 }  // 24 = 8 效价桶 × 3 动作
impl AlayaVijnana {
    fn bucket(valence) = ((valence+100)/200*8).clamp(0,7)
    fn index(valence, action) = bucket*3 + (Eat=0/Rest=1/Explore=2)
    pub fn perfume(&mut self, e: &Episode) {
        let tag = (e.valence/100).clamp(-1,1);            // 归一化效价价签
        seeds[idx] += perfuming_rate * (tag - seeds[idx]); // 极小 α EMA（慢累积）
    }
    pub fn bias(&self, valence, action) -> f64 { seeds[index(valence, action)] }
}
// 测试：alaya_perfumes_slowly（单 tick 变化 <0.01）、bias_reflects_perfumed_association（低效价探索熏成负价签）、frozen_alaya_stays_zero

// snn.rs —— LIF 神经元
pub struct LifNeuron { pub v, threshold, tau_leak, refractory, refractory_left }
pub fn step(&mut self, current: f64) -> Option<f64> {
    if refractory_left > 0 { refractory_left -= 1; v = 0; return None; }
    v += current - tau_leak * v;                         // 泄漏 + 积分
    if v >= threshold { v = 0; refractory_left = refractory; Some(1.0) } else { None }
}
// 测试：lif_fires_above_threshold_and_resets、firing_rate_monotonic_in_current、earlier_spike_encodes_stronger_stimulus
```

全仓 188 测试 0 失败（新增 6 条）。

逐条裁决（PASS/FAIL + 承重杀线）：

命题A（alaya 熏习语义）：`perfume` 用「归一化效价」作价签做 EMA，`bias` 返回该价签。这是否正确对应 §3 的「业力=动作→效价后果的价签统计」？还是「价签」应编码**后果**（下一效价/死亡），而非**当次效价**？给唯一判定。

命题B（断言2 与 mind 的张力）：规格断言 `alaya_seed_biases_offspring_behavior` 要「子代在 valence<0 时选 Explore 概率显著低于野生」。但当前 mind 的 `act_by_free_energy` 有**能量安全门**（Explore 的 epistemic 项只在 valence≥0 时非零），valence<0 时本来就绝不选 Explore——断言2 的前提「野生在负效价选 Explore」不成立。怎么接线才让断言2 可测且不破坏安全门？还是断言2 该改判据？

命题C（SNN 正确性）：LIF 的泄漏项 `v += current - tau_leak*v`、发放复位、不应期，是否正确？三断言是否真的锁住「率码 + 时间码 + 复位」三性质，还是漏了「不应期内不发」这一性质？

命题D（接线方向）：alaya 挂 `HeritableOrganism`（reproduce 传熏习后 alaya），SNN 挂 `coupling`（`use_snn` 开关，默认关）。这个接线方向对不对？alaya 的 bias 该接进 mind 的哪个决策点（derive_goal 还是 act_by_free_energy）？

末行 VERDICT=PASS/FAIL。
