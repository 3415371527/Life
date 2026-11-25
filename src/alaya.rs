//! 阿莱耶识（alaya）：第八识底质——低维、慢时标的**可遗传先验**（种子识）。
//!
//! 区别于快记忆（`memory.rs` 的前六识显性内容，每 tick 记、环形丢）：
//! alaya 是「底质」，跨代存、慢累积、内容被压缩成先验而非逐条日志。
//! 工程映射（PROJECT-DEFINITION §3）：
//! - 藏识/种子识 = `AlayaVijnana.seeds`（8 效价桶 × 3 动作 = 24 格先验）
//! - 熏习 = `perfume`（极小 α 的 EMA，把 Episode 的内容特异签名写入种子）
//! - 业力 = `bias`（该效价下该动作的价签，正=有利、负=危险，作为行动先验偏置）
//! - 跨世留存 = 子代在空情景记忆下仍受亲代先验偏置（由 evolve 的 reproduce 传熏习后 alaya）

use crate::memory::Episode;
use crate::soma::Action;

/// 效价桶数（-100..100 均分 8 桶）。
pub const VALENCE_BUCKETS: usize = 8;
/// 动作数（Eat/Rest/Explore）。
pub const ACTIONS: usize = 3;
/// 种子总数 = 8 × 3。
pub const SEED_COUNT: usize = VALENCE_BUCKETS * ACTIONS;
/// 默认熏习率：极小 α（慢累积，区别于快记忆的单次整写）。
pub const DEFAULT_PERFUMING_RATE: f64 = 0.001;

/// 藏识底质：24 个种子，每格存「该效价桶下该动作的价签先验」。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AlayaVijnana {
    pub seeds: [f64; SEED_COUNT],
    pub perfuming_rate: f64,
}

impl AlayaVijnana {
    pub fn new(perfuming_rate: f64) -> Self {
        Self {
            seeds: [0.0; SEED_COUNT],
            perfuming_rate,
        }
    }

    pub fn default() -> Self {
        Self::new(DEFAULT_PERFUMING_RATE)
    }

    fn bucket(valence: f64) -> usize {
        let v = ((valence + 100.0) / 200.0).clamp(0.0, 1.0);
        ((v * VALENCE_BUCKETS as f64) as usize).min(VALENCE_BUCKETS - 1)
    }

    fn action_idx(action: Action) -> usize {
        match action {
            Action::Eat => 0,
            Action::Rest => 1,
            Action::Explore => 2,
        }
    }

    fn index(valence: f64, action: Action) -> usize {
        Self::bucket(valence) * ACTIONS + Self::action_idx(action)
    }

    /// 熏习：极小 α 的 EMA，把 Episode 的**后果价签**（动作→后果效价）写入对应种子。
    /// 桶键用上下文效价 `e.valence`，价签用**后果** `e.next_valence`（死亡=最强负标签）。
    /// 慢累积：单 tick 最大变化 = α × |价签 − 旧值| ≤ α × 2。
    pub fn perfume(&mut self, e: &Episode) {
        let idx = Self::index(e.valence, e.action);
        let tag = crate::soma::normalize_valence(e.next_valence).clamp(-1.0, 1.0);
        self.seeds[idx] += self.perfuming_rate * (tag - self.seeds[idx]);
    }

    /// 业力：该效价下该动作的价签先验（正=有利、负=危险）。
    pub fn bias(&self, valence: f64, action: Action) -> f64 {
        self.seeds[Self::index(valence, action)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mind::Goal;

    fn ep(valence: f64, action: Action, next_valence: f64) -> Episode {
        Episode {
            stimulus_id: 0,
            valence,
            goal: Goal::Homeostasis,
            action,
            next_valence,
        }
    }

    /// 断言1（alaya_perfumes_slowly）：单 tick 熏习的种子最大变化 < 快记忆单次写入量(1.0)的 1/100。
    #[test]
    fn alaya_perfumes_slowly() {
        let mut a = AlayaVijnana::default();
        let before = a.seeds;
        a.perfume(&ep(-80.0, Action::Explore, -100.0)); // 低效价探索 → 死
        let max_change = a
            .seeds
            .iter()
            .zip(before.iter())
            .map(|(x, y)| (x - y).abs())
            .fold(0.0_f64, f64::max);
        assert!(
            max_change < 0.01,
            "熏习过快：单 tick 种子最大变化 {max_change} 应 < 0.01"
        );
    }

    /// 断言2 的机制前提：反复熏习「低效价探索→死」后，bias 学到负价签（危险）。
    /// 关键：价签用后果（death=-100），而非当次效价——桶键用当次效价 -80，价签用后果 -100。
    #[test]
    fn bias_reflects_perfumed_association() {
        let mut a = AlayaVijnana::default();
        for _ in 0..2000 {
            a.perfume(&ep(-80.0, Action::Explore, -100.0));
        }
        assert!(
            a.bias(-80.0, Action::Explore) < -0.8,
            "低效价探索→死应熏习成强负价签，实际 {}",
            a.bias(-80.0, Action::Explore)
        );
        // 未熏习的格子仍为 0（野生底质）。
        assert_eq!(a.bias(80.0, Action::Rest), 0.0);
        // 同一桶内不同动作的价签可区分（后果不同）——命题A 的承重杀线。
        let mut b = AlayaVijnana::default();
        for _ in 0..2000 {
            b.perfume(&ep(-80.0, Action::Eat, 0.0)); // 低效价吃 → 回到稳态
        }
        assert!(
            b.bias(-80.0, Action::Eat) > -0.1,
            "低效价吃（后果 0）应是非负价签，实际 {}",
            b.bias(-80.0, Action::Eat)
        );
    }

    /// 断言3 的机制前提：不 perfume（冻结）时，底质恒为零（无跨世偏置来源）。
    #[test]
    fn frozen_alaya_stays_zero() {
        let a = AlayaVijnana::default();
        assert_eq!(a.seeds, [0.0; SEED_COUNT]);
        assert_eq!(a.bias(-80.0, Action::Explore), 0.0);
    }
}
