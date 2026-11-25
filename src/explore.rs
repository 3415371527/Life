//! 自适应探索策略（方向 5）：
//! 1. 探索温度由 `arousal`（唤醒）经**连续函数**导出（非查表）。
//! 2. 探索边界从**后果学**（RW），非固定 `explore_cost`——学到「探索有害」就提前停止探索。
//!
//! 诚实口径（codex 一审：「好奇有界」部分已被 explore_cost 覆盖，真正非冗余的只有
//! 「边界从后果学到，而非固定参数」——本模块只做这一条，改名「学习型探索边界」）。

/// 探索温度：arousal（唤醒 0..1）→ 探索倾向 0..1，**连续单调**（非查表）。
/// 高 arousal（警觉/兴奋）→ 更探索；低 arousal（平静/疲惫）→ 更保守。
pub fn exploration_temperature(arousal: f64) -> f64 {
    arousal.clamp(0.0, 1.0)
}

/// 学习型探索边界：探索值从后果学（RW），边界 = 探索值是否 > 0。
/// 初始乐观（0.5 = 探索）；观察到负后果 → 探索值降 → 跨过 0 就停止探索（转利用）。
#[derive(Debug, Clone)]
pub struct AdaptiveExplorer {
    /// 学到的探索值（-1..1，正=探索有利、负=探索有害）。
    pub explore_value: f64,
    alpha: f64,
}

impl AdaptiveExplorer {
    pub fn new(alpha: f64) -> Self {
        Self {
            explore_value: 0.5, // 初始乐观：默认探索
            alpha: alpha.clamp(0.0, 1.0),
        }
    }

    /// 观察一次探索的后果（-1..1），RW 更新探索值。
    pub fn observe(&mut self, outcome: f64) {
        self.explore_value += self.alpha * (outcome.clamp(-1.0, 1.0) - self.explore_value);
    }

    /// 是否该探索：探索值 > 0（学到探索有利才探索，否则停止=转利用）。
    /// 「何时停止」由后果决定（学习型），不是固定阈值。
    pub fn should_explore(&self) -> bool {
        self.explore_value > 0.0
    }

    /// 自适应探索温度：基础温度（arousal）被学到的探索值门控——探索值为负时压到 0（停止）。
    pub fn temperature(&self, arousal: f64) -> f64 {
        exploration_temperature(arousal) * self.explore_value.max(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 温度是 arousal 的连续单调函数（非查表）。
    #[test]
    fn temperature_monotonic_in_arousal() {
        let low = exploration_temperature(0.2);
        let mid = exploration_temperature(0.5);
        let high = exploration_temperature(0.8);
        assert!(low < mid && mid < high, "arousal 越高温度越高（连续单调）");
    }

    /// 学习型边界：连续负后果 → 探索值降到 ≤0 → 停止探索（转利用）。
    #[test]
    fn learned_boundary_stops_after_negative_outcomes() {
        let mut e = AdaptiveExplorer::new(0.1);
        assert!(e.should_explore(), "初始乐观应探索");
        for _ in 0..20 {
            e.observe(-0.9); // 探索→强烈危险
        }
        assert!(!e.should_explore(), "学到探索有害后应停止探索");
    }

    /// 消融杀线：停止时机随后果**强度**不同——强烈负后果更早停、温和负后果更晚停。
    /// 这证明边界是「学」出来的（后果驱动），不是固定 explore_cost（固定则不随后果变）。
    #[test]
    fn learned_boundary_stop_timing_depends_on_outcome_strength() {
        fn steps_until_stop(outcome: f64) -> usize {
            let mut e = AdaptiveExplorer::new(0.1);
            for i in 0..100 {
                if !e.should_explore() {
                    return i;
                }
                e.observe(outcome);
            }
            100
        }
        let strong = steps_until_stop(-0.9);
        let mild = steps_until_stop(-0.1);
        assert!(
            strong < mild,
            "强烈负后果应更早停止探索（学习型边界），实际 strong={strong} mild={mild}"
        );
    }
}
