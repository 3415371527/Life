你是对抗评审（第二路）。不放水。逐条结论，末行 VERDICT=PASS/FAIL。

背景：上一轮你审 alaya/snn 给了 FAIL，两条承重：B「bias 无条件减、能复活被锁死的 Explore，ALAYA_SCALE=100 过大」；D「snn_encode 只保号饱和、时间码是摆设」。本轮两条已修。

B 修法（贴关键）：
- `ALAYA_SCALE` 100 → **20**：bias 幅度 ±20，小于深度亏空时 Eat vs Explore 的务实差距（~70），先验无法推翻生存优先。
- `expected_free_energy` 里 bias 加**安全门**：
```rust
let alaya_prior = if action == Action::Explore && valence < 0.0 {
    0.0  // 亏空时 Explore 一票否决，bias 不复活
} else {
    -self.alaya.bias(valence, action) * ALAYA_SCALE
};
```
- 行为测试改用**谨慎脑 λ=2**（认识论价值小，ALAYA_SCALE=20 的先验足以在盈余区翻转探索）。
- 补 `positive_bias_does_not_revive_gated_explore`：熏习「探索→大获（正后果）」后，深度亏空 -60 仍选 Eat（正 bias 不复活被锁死的 Explore）。

D 修法（贴关键）：
```rust
fn snn_encode(valence: f64) -> f64 {
    let current = valence.abs() / 100.0;              // 亚阈值电流（<1），靠累积触发
    let mut neuron = LifNeuron::new(1.0, 0.0, 0);
    let latency = (0..100).find(|_| neuron.step(current).is_some());  // 首脉冲时延
    let magnitude = match latency {
        Some(t) => 100.0 / (1.0 + t as f64),          // 时间码：越早 → 幅度越大（非线性）
        None => 0.0,
    };
    if valence >= 0.0 { magnitude } else { -magnitude }
}
```
- 补 `snn_encoding_uses_first_spike_latency`：强刺激编码幅度更大、80→50（非线性饱和非恒等）、0→0、符号保持。

全仓 194 测试 0 失败 + 1 ignored bench。

逐条裁决（PASS/FAIL）：
1. B 的安全门 + ALAYA_SCALE=20 是否已让「bias 不复活被锁死的 Explore」被代码强制且被测试验证？
2. D 的 snn_encode 是否已真正读取首脉冲时延（时间码），不再是保号饱和摆设？
3. 是否还有任何承重杀线未补，还是可以翻 PASS？

末行 VERDICT=PASS/FAIL。
