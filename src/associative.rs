//! 身份键控的联想学习（Rescorla-Wagner）：学「是哪个刺激预测哪个后果」。
//!
//! 这是 codex 三审 FAIL 后「身份 vs 评价坍缩」的固化层落点——
//! - `alaya`（低维压缩慢先验，`valence-bucket × action` 键控）是**身份无关**的一般倾向；
//! - 本模块（`stimulus_id → 预测值`）是**身份键控**的「这个刺激预测什么后果」。
//! 身份特定判别是这里的活，alaya 不抢（codex 二审②「分工」的真正机制版）。
//!
//! 诚实口径（避免 codex 三审①的误归因）：
//! - 这是**单刺激** RW：`V[S] += α·(outcome − V[S])`。单 cue 无复合，blocking 不适用；
//! - 后果是**立即** next_valence（一步，无延迟），故不需要资格迹（资格迹是 TD(λ) 的部件，
//!   RW 本身不含时间信用分配，这里不 claim）；
//! - 用 `α` 表学习率、`outcome` 表后果，**不引入 λ 符号**（避免与 TD(λ) 的资格迹衰减率撞车）。

use std::collections::HashMap;

/// 动作倾向：识别块的预测 → 行为层的「趋近/回避/中性」。
/// 这是「识别块（眼前是什么→预测什么）→ 动作」的桥（codex 一审④「行为层不读身份」的落点）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Orientation {
    /// 预测负后果（危险）→ 躲。
    Avoid,
    /// 无预测 / 无后果 → 无所谓（过眼就忘）。
    Neutral,
    /// 预测正后果（食物/好）→ 趋近。
    Approach,
}

/// 身份键控的 RW 联想学习者。
#[derive(Debug, Clone)]
pub struct Associative {
    /// 每个刺激身份学到的预测值 V（后果效价的期望，越偏离 0 越「预测了后果」）。
    values: HashMap<u32, f64>,
    /// 学习率 α（0..1，越大学得越快越抖）。
    alpha: f64,
}

impl Associative {
    pub fn new(alpha: f64) -> Self {
        Self {
            values: HashMap::new(),
            alpha: alpha.clamp(0.0, 1.0),
        }
    }

    /// 一次学习：刺激 `stimulus_id` 的后果是 `outcome`（调用方已归一化到 −1..1）。
    /// RW 更新：V[S] += α·(outcome − V[S])。
    pub fn learn(&mut self, stimulus_id: u32, outcome: f64) {
        let v = self.values.entry(stimulus_id).or_insert(0.0);
        *v += self.alpha * (outcome.clamp(-1.0, 1.0) - *v);
    }

    /// 预测：刺激 `stimulus_id` 预测的后果（没学过 → 0 = 无预测，诚实「新刺激」）。
    pub fn predict(&self, stimulus_id: u32) -> f64 {
        self.values.get(&stimulus_id).copied().unwrap_or(0.0)
    }

    /// 该刺激的「有用度」= 学到的预测强度 |V|。V 显著偏离 0 → 这个刺激预测了后果 →
    /// 值得记；V≈0 → 无预测力 → 过眼就忘。这是「有用记忆」的判别量（不是 |valence|+|next_valence|）。
    pub fn salience(&self, stimulus_id: u32) -> f64 {
        self.predict(stimulus_id).abs()
    }

    /// 是否学过这个刺激（有学习记录）。`predict` 对没学过的返回 0（无法区分「学了 0」和「没学」），
    /// 用这个区分——已学过 = 这个刺激被 `learn` 驱动过。
    pub fn known(&self, stimulus_id: u32) -> bool {
        self.values.contains_key(&stimulus_id)
    }

    /// 泛化预测（方向 6「刺激泛化」）：未见过的新刺激，按与已学刺激的相似度**加权平均**预测。
    /// - 相似度由调用方提供（如「同类别=1，异类别=0」或「1/(1+距离)」）。
    /// - 无相似刺激（总权重 ≤ 0）→ 0（诚实的新刺激）。
    /// 这样「摸到一块新石头」不再预测 0，而是借鉴「摸过石头」的已有预测。
    pub fn predict_generalized(&self, stimulus_id: u32, similarity: impl Fn(u32, u32) -> f64) -> f64 {
        let mut total_weight = 0.0;
        let mut weighted = 0.0;
        for (&k, &v) in &self.values {
            let w = similarity(stimulus_id, k).max(0.0);
            total_weight += w;
            weighted += w * v;
        }
        if total_weight <= 0.0 {
            0.0
        } else {
            weighted / total_weight
        }
    }

    /// 识别块产出：刺激 S 的预测后果 → 动作倾向。这是身份进入行为层的唯一出口——
    /// 同一效价下，「摸石头」和「摸树」若学到的后果不同，动作倾向就不同（行为层可分）。
    pub fn orient(&self, stimulus_id: u32) -> Orientation {
        let v = self.predict(stimulus_id);
        if v < -0.1 {
            Orientation::Avoid
        } else if v > 0.1 {
            Orientation::Approach
        } else {
            Orientation::Neutral
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// RW 收敛到后果均值：反复学 outcome=0.8，V 逼近 0.8。
    #[test]
    fn rw_converges_to_outcome() {
        let mut a = Associative::new(0.5);
        for _ in 0..100 {
            a.learn(1, 0.8);
        }
        assert!(
            (a.predict(1) - 0.8).abs() < 0.01,
            "RW 应收敛到后果均值，实际 {}",
            a.predict(1)
        );
    }

    /// 身份键控 + 反转测试（codex 一审④/二审②/三审④ 的「摸石头=摸树坍缩」的判别杀线）：
    /// 石头和树最初后果相同（都是 0），学到的预测都是 0；后来「石头→危险」、树不变——
    /// RW 按身份把石头的预测值拉负，树保持 0。alaya 的 (valence-bucket × action) 键分不开这俩，
    /// 身份键控的 RW 分得开。
    #[test]
    fn rw_learns_identity_specific_contingency() {
        let mut a = Associative::new(0.5);
        // 石头(1) 和 树(2)：最初都无后果。
        for _ in 0..20 {
            a.learn(1, 0.0); // 摸石头 → 无变化
            a.learn(2, 0.0); // 摸树 → 无变化
        }
        assert!(a.predict(1).abs() < 0.01, "石头初始应≈0");
        assert!(a.predict(2).abs() < 0.01, "树初始应≈0");
        // 反转：石头突然变成危险刺激（摸石头→受伤），树不变。
        for _ in 0..20 {
            a.learn(1, -1.0); // 石头 → 危险
        }
        assert!(
            a.predict(1) < -0.5,
            "石头应学到危险（V<−0.5），实际 {}",
            a.predict(1)
        );
        assert!(
            a.predict(2).abs() < 0.01,
            "树应不受影响（身份可分，不坍缩），实际 {}",
            a.predict(2)
        );
    }

    /// held-out：没见过的刺激预测 = 0（新刺激，不是跨身份混同）。
    #[test]
    fn rw_held_out_is_zero() {
        let mut a = Associative::new(0.5);
        a.learn(1, 0.8);
        a.learn(2, -0.6);
        assert_eq!(a.predict(99), 0.0);
        assert_eq!(a.salience(99), 0.0);
    }

    /// 行为读出口（codex 一审④「行为层不读身份」的杀线）：动作倾向按身份走——
    /// 食物→趋近、危险→躲、石头→中性；反转「石头→危险」后倾向翻转。
    #[test]
    fn orient_uses_identity_specific_prediction() {
        let mut a = Associative::new(0.5);
        for _ in 0..50 {
            a.learn(1, 0.8); // 食物 → 好
            a.learn(2, -0.8); // 危险 → 坏
            a.learn(3, 0.0); // 石头 → 无后果
        }
        assert_eq!(a.orient(1), Orientation::Approach, "食物应趋近");
        assert_eq!(a.orient(2), Orientation::Avoid, "危险应躲");
        assert_eq!(a.orient(3), Orientation::Neutral, "石头应中性");
        // 反转：石头(3) 变成危险 → 动作倾向翻转（身份键控，行为层可分）。
        for _ in 0..50 {
            a.learn(3, -0.8);
        }
        assert_eq!(a.orient(3), Orientation::Avoid, "石头变危险后应躲");
    }

    /// 方向 6 杀线（刺激泛化）：未见过的新刺激（与已学刺激相似）能被预测（非 0），
    /// 而精确 `predict` 仍是 0（没学过）。
    #[test]
    fn generalization_predicts_similar_stimuli() {
        let mut a = Associative::new(0.5);
        for _ in 0..50 {
            a.learn(1, 0.5); // 石头(1) → 好
            a.learn(10, -0.5); // 树(10) → 坏
        }
        // 相似度：同「十位」= 同类别。
        let similarity = |x: u32, y: u32| if x / 10 == y / 10 { 1.0 } else { 0.0 };

        // 新石头(5，同类别、没学过) → 泛化到 0.5（非 0）。
        let v5 = a.predict_generalized(5, similarity);
        assert!((v5 - 0.5).abs() < 0.01, "新石头(5)应泛化到 0.5，实际 {v5}");
        // 精确 predict(5) = 0（没学过）。
        assert_eq!(a.predict(5), 0.0, "精确匹配未见过=0");
        // 新树(15) → 泛化到 -0.5。
        let v15 = a.predict_generalized(15, similarity);
        assert!((v15 - (-0.5)).abs() < 0.01, "新树(15)应泛化到 -0.5，实际 {v15}");
    }

    /// 方向 6 单调性杀线：预测随相似度单调——越接近已学刺激，预测越接近其值。
    #[test]
    fn generalization_monotonic_in_similarity() {
        let mut a = Associative::new(0.5);
        for _ in 0..50 {
            a.learn(1, 0.5); // 石头(1) → 好
            a.learn(10, -0.5); // 树(10) → 坏
        }
        // 相似度 = 1/(1+距离)：越近越相似。
        let similarity = |x: u32, y: u32| 1.0 / (1.0 + (x as i64 - y as i64).abs() as f64);

        // 刺激 3 更接近石头(1)，刺激 8 更接近树(10)。
        let v3 = a.predict_generalized(3, similarity);
        let v8 = a.predict_generalized(8, similarity);
        assert!(v3 > v8, "越接近 rock 预测越正，越接近 tree 预测越负（单调）");
        assert!(v3 > 0.0, "新刺激(3)应泛化到正（rock 侧）");
        assert!(v8 < 0.0, "新刺激(8)应泛化到负（tree 侧）");
    }
}
