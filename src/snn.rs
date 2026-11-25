//! 脉冲神经网络（SNN）：LIF 神经元——电信号 / 时间编码，服务于体→脑通路。
//!
//! PROJECT-DEFINITION §4.1：`SomaticSignal.valence → 电流 → spike train → 发放率/首脉冲时延`
//! 作为体感编码喂给 Mind（在 variational 去噪之后）。保留原标量路径为基准，默认关。
//! 三种编码性质（最小可测）：
//! - 率码：电流越大，发放率越高。
//! - 时间码：刺激越强，首脉冲越早。
//! - 复位：超阈值发放后膜电位复位。

/// LIF（Leaky Integrate-and-Fire）神经元。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LifNeuron {
    /// 膜电位。
    pub v: f64,
    /// 发放阈值。
    pub threshold: f64,
    /// 泄漏速率（越大，膜电位衰减越快）。
    pub tau_leak: f64,
    /// 不应期（步数）。
    pub refractory: u64,
    /// 剩余不应期步数。
    refractory_left: u64,
}

impl LifNeuron {
    pub fn new(threshold: f64, tau_leak: f64, refractory: u64) -> Self {
        Self {
            v: 0.0,
            threshold,
            // tau_leak 是「每步泄漏分数」，必须 ∈ [0,1]（=0 无泄漏，=1 全泄），否则积分发散/振荡。
            tau_leak: tau_leak.clamp(0.0, 1.0),
            refractory,
            refractory_left: 0,
        }
    }

    /// 一步：膜电位 + 泄漏 + 阈值发放 + 不应期。
    /// 返回 `Some(1.0)` = 发放，`None` = 未发放。
    pub fn step(&mut self, current: f64) -> Option<f64> {
        if self.refractory_left > 0 {
            self.refractory_left -= 1;
            self.v = 0.0; // 不应期内复位
            return None;
        }
        // 泄漏（向静息电位 0 衰减）+ 电流积分。
        self.v += current - self.tau_leak * self.v;
        if self.v >= self.threshold {
            self.v = 0.0; // 发放后复位
            self.refractory_left = self.refractory;
            Some(1.0)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 断言1：超阈值发放并复位。
    #[test]
    fn lif_fires_above_threshold_and_resets() {
        let mut n = LifNeuron::new(1.0, 0.0, 0);
        assert_eq!(n.step(2.0), Some(1.0), "超阈值应发放");
        assert!(n.v < 1.0, "发放后膜电位应复位");
        // 亚阈值不发放。
        assert_eq!(n.step(0.2), None);
    }

    /// 断言2（率码）：电流越大，发放率越高。
    #[test]
    fn firing_rate_monotonic_in_current() {
        let rate = |current: f64| {
            let mut n = LifNeuron::new(1.0, 0.1, 1);
            let mut spikes = 0;
            for _ in 0..100 {
                if n.step(current).is_some() {
                    spikes += 1;
                }
            }
            spikes
        };
        let lo = rate(0.5);
        let hi = rate(1.5);
        assert!(hi > lo, "电流越大发放率越高：{lo} vs {hi}");
    }

    /// 断言3（时间码）：刺激越强，首脉冲越早。
    #[test]
    fn earlier_spike_encodes_stronger_stimulus() {
        let first_spike = |current: f64| {
            let mut n = LifNeuron::new(1.0, 0.0, 0);
            for t in 0..100 {
                if n.step(current).is_some() {
                    return t;
                }
            }
            u64::MAX
        };
        let weak = first_spike(0.2);
        let strong = first_spike(0.4);
        assert!(strong < weak, "强刺激首脉冲应更早：{strong} vs {weak}");
    }

    /// 断言4：不应期内不发——发放后连续 `refractory` 步即使超阈电流也返 None 且膜电位保持 0。
    #[test]
    fn refractory_blocks_firing() {
        let mut n = LifNeuron::new(1.0, 0.0, 3);
        assert_eq!(n.step(10.0), Some(1.0), "首次超阈应发放");
        for _ in 0..3 {
            assert_eq!(n.step(10.0), None, "不应期内不应发放");
            assert_eq!(n.v, 0.0, "不应期内膜电位应保持 0");
        }
        assert_eq!(n.step(10.0), Some(1.0), "不应期结束应再次发放");
    }
}
