//! 审美（aesthetics）：内在动机驱动的偏好（冲突特征下的 tradeoff，非"全要"）。
//!
//! 对应 FRONTIER-SURVEY §8（内在动机 Oudeyer）与 NORTH-STAR L4 的教训：
//! 正单调特征上"全要"（`[1,1,1,1]`）反而赢过学出来的偏好——要证明真偏好，
//! 域里必须有**冲突特征**（越多 A 意味着越少 B）。本模块落地：
//! - `Experience`：新颖度（内在动机正向）+ 风险（代价）——冲突（越新颖越危险）。
//! - `Aesthetics`：风险厌恶 λ（"口味"），评分 = √新颖 − λ·风险（凹效用，边际递减）。
//! - **内部最优**：凹效用 + 冲突前沿 ⇒ 最优是平衡点，不是极端（真 tradeoff，非"全要"）。
//!
//! 集成进 Mind 的探索决策（用审美选择"探索什么"）待下一步。

/// 审美经验：新颖度（0..1，越高越新奇）+ 风险（0..1，越高越危险）——冲突特征。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Experience {
    pub novelty: f64,
    pub risk: f64,
}

/// 审美：风险厌恶系数 λ（"口味"，越高越避害）。
/// 评分 = √新颖 − λ·风险。内在动机：新颖是内在正向（无需外部回报）；风险是代价。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aesthetics {
    pub risk_aversion: f64,
}

impl Aesthetics {
    pub fn new(risk_aversion: f64) -> Self {
        Self {
            risk_aversion: risk_aversion.max(0.0),
        }
    }

    /// 审美评分：凹效用（新颖边际价值递减）+ 线性风险代价。
    pub fn judge(&self, exp: &Experience) -> f64 {
        exp.novelty.sqrt() - self.risk_aversion * exp.risk
    }

    /// 在候选经验里选出审美最优（评分最高）。
    pub fn prefer(&self, candidates: &[Experience]) -> Option<Experience> {
        candidates
            .iter()
            .copied()
            .max_by(|a, b| {
                self.judge(a)
                    .partial_cmp(&self.judge(b))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 冲突前沿：新颖度 = 风险（越新越危险）。
    fn frontier() -> Vec<Experience> {
        (1..=9)
            .map(|i| {
                let n = i as f64 / 10.0;
                Experience { novelty: n, risk: n }
            })
            .collect()
    }

    /// 审美是平衡点的 tradeoff，不是"全要"取最大新颖。
    #[test]
    fn aesthetic_prefers_balanced_not_naive_max() {
        let judge = Aesthetics::new(1.0);
        let best = judge.prefer(&frontier()).unwrap();
        // 凹效用下内部最优 ≈ 0.25，而非极端 0.9。
        assert!(
            best.novelty < 0.9 && best.novelty > 0.1,
            "审美应取平衡点，实际 novelty={}",
            best.novelty
        );
        assert!(
            (best.novelty - 0.25).abs() < 0.15,
            "平衡点应≈0.25，实际 {}",
            best.novelty
        );
    }

    /// "全要"是退化的：λ=0（完全忽略风险）→ 取最大新颖（单调）。
    #[test]
    fn naive_all_want_is_degenerate() {
        let naive = Aesthetics::new(0.0);
        let best = naive.prefer(&frontier()).unwrap();
        assert_eq!(best.novelty, 0.9); // 全要 → 取最大
    }

    /// 口味影响选择：低风险厌恶更求新，高风险厌恶更求稳。
    #[test]
    fn risk_aversion_shapes_preference() {
        let adventurous = Aesthetics::new(0.3);
        let cautious = Aesthetics::new(3.0);
        let best_adv = adventurous.prefer(&frontier()).unwrap();
        let best_caut = cautious.prefer(&frontier()).unwrap();
        // 冒险者偏好更新颖的，谨慎者偏好更安全的。
        assert!(
            best_adv.novelty > best_caut.novelty,
            "低风险厌恶应更求新"
        );
    }

    /// 审美区分冲突 vs 非冲突：给定两候选（高新颖高风险 vs 中新颖低风险），
    /// 谨慎审美不选"高新颖高风险"。
    #[test]
    fn cautious_aesthetic_avoids_high_risk() {
        let cautious = Aesthetics::new(2.0);
        let candidates = vec![
            Experience { novelty: 0.9, risk: 0.9 },
            Experience { novelty: 0.4, risk: 0.1 },
        ];
        let best = cautious.prefer(&candidates).unwrap();
        assert_eq!(best.novelty, 0.4); // 不选高风险的高新颖
    }
}
