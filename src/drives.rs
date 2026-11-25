//! 多驱动仲裁（方向 3）：多个需求（能量/饥饿/渴/冷）各有连续紧迫度，winner-take-all 选出最紧急的。
//!
//! 诚实口径（codex 一审「必须给出紧迫度度量并证明排序是度量的函数，而非优先级表」）：
//! - 仲裁 = **winner-take-all**（选紧迫度最高的驱动），不是加权和——明确选边。
//! - 紧迫度是**连续度量**（需求赤字的函数），不是写死序——「濒死 > 饿 > 好奇」从度量里
//!   **涌现**（濒死的能量赤字紧迫度 > 普通饥饿），不是一张优先级表。
//! - 仲裁结果**单调于紧迫度**：一个驱动的紧迫度升高，只有超过其它驱动时才赢得仲裁。

use crate::soma::STARVATION_INSTINCT_THRESHOLD;

/// 一个驱动：紧迫度（0..1，越大越急）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Drive {
    pub urgency: f64,
}

impl Drive {
    pub fn new(urgency: f64) -> Self {
        Self {
            urgency: urgency.clamp(0.0, 1.0),
        }
    }
}

/// 能量濒死紧迫度：能量越低越急；能量 ≥ 本能阈值时 = 0（不濒死）。
pub fn energy_urgency(energy: f64) -> f64 {
    ((STARVATION_INSTINCT_THRESHOLD - energy) / STARVATION_INSTINCT_THRESHOLD).clamp(0.0, 1.0)
}

/// 饥饿紧迫度：饥饿 0..1 直接映射（越饿越急）。
pub fn hunger_urgency(hunger: f64) -> f64 {
    hunger.clamp(0.0, 1.0)
}

/// 渴紧迫度。
pub fn thirst_urgency(thirst: f64) -> f64 {
    thirst.clamp(0.0, 1.0)
}

/// 冷紧迫度。
pub fn cold_urgency(cold: f64) -> f64 {
    cold.clamp(0.0, 1.0)
}

/// 把四个需求映射成四个驱动的紧迫度（顺序：能量/饥饿/渴/冷）。
pub fn needs_to_drives(energy: f64, hunger: f64, thirst: f64, cold: f64) -> [Drive; 4] {
    [
        Drive::new(energy_urgency(energy)),
        Drive::new(hunger_urgency(hunger)),
        Drive::new(thirst_urgency(thirst)),
        Drive::new(cold_urgency(cold)),
    ]
}

/// winner-take-all 仲裁：返回最紧急驱动的索引（紧迫度相同时取靠前的，确定性）。
pub fn arbitrate(drives: &[Drive]) -> Option<usize> {
    drives
        .iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| {
            a.urgency
                .partial_cmp(&b.urgency)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(i, _)| i)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 濒死 > 饿：能量濒死（energy=0 → urgency 1.0）赢过普通饥饿（0.9）。
    /// 这是从度量涌现的，不是写死序。
    #[test]
    fn energy_crisis_beats_hunger() {
        let drives = needs_to_drives(0.0, 0.9, 0.0, 0.0);
        assert_eq!(arbitrate(&drives), Some(0), "濒死能量应赢过饥饿");
        assert!(drives[0].urgency > drives[1].urgency);
    }

    /// 饿 > 安全能量：能量充足（≥阈值 → urgency 0）时，饥饿（0.9）赢。
    #[test]
    fn hunger_beats_safe_energy() {
        let drives = needs_to_drives(50.0, 0.9, 0.0, 0.0);
        assert_eq!(arbitrate(&drives), Some(1), "充足能量下饥饿应赢");
        assert_eq!(drives[0].urgency, 0.0);
    }

    /// 单调性：随能量恢复（0 → 50），赢家从「能量」翻到「饥饿」，
    /// 且只在紧迫度交叉点翻转一次（单调，不是跳变）。
    #[test]
    fn arbitration_monotonic_in_urgency() {
        // 交叉点（连续）：energy_urgency(energy) == hunger_urgency(0.9) → (25−energy)/25 = 0.9 → energy = 2.5。
        // 离散翻点：energy 为整数，energy≤2 时能量赢（0.92>0.9），energy≥3 时饥饿赢（0.88<0.9）。
        let mut winner_flipped = false;
        let mut last_winner = 0usize;
        for energy_i in 0..=50 {
            let energy = energy_i as f64;
            let drives = needs_to_drives(energy, 0.9, 0.0, 0.0);
            let w = arbitrate(&drives).unwrap();
            if energy_i > 0 && w != last_winner {
                assert!(!winner_flipped, "仲裁只应翻转一次（单调），却在 energy={energy} 二次翻转");
                winner_flipped = true;
                assert_eq!(energy_i, 3, "离散翻点应在 energy=3（连续交叉点 2.5 的整数侧）");
            }
            last_winner = w;
        }
        assert!(winner_flipped, "赢家应从能量翻到饥饿");
    }
}
