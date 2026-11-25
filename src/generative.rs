//! 生成模型（generative）：脑对"动作 → 下一效价"的预测模型（FEP 的核心）。
//!
//! 对应 FRONTIER-SURVEY §1（主动推理 FEP）——把"一位恒温器"升级为真生成模型：
//! - `GenerativeModel`：参数化的动力学模型（惯性 + 动作增益），而非硬编码的 `energy - setpoint`。
//! - `predict`：生成对下一效价的预测（先验）。
//! - `prediction_error`：实际 − 预测（自由能/意外的代理）。
//! - `learn`：用预测误差做 delta 规则更新（= 对平方误差的梯度下降），预测误差递减 = 变分推理。
//!
//! 这是"脑 = 对隐状态的变分推理"的最小真实落地：有参数、有预测、有误差、有学习。
//! 集成进 `Thought`（用学习到的模型替换固定线性外推）待下一步。

/// 生成模型：线性动力学 `next = inertia·current + action_gain·action`。
/// 可扩展为 `order` 阶多项式（认知复杂度旋钮）：order=1 即原线性模型，
/// order>1 在归一化效价上叠加高阶项（线性动力学下学习到 ≈0，但成本 ∝ order）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GenerativeModel {
    /// 状态自回归系数（当前效价 → 下一效价的惯性）。
    pub inertia: f64,
    /// 动作效应系数（动作 → 效价变化）。
    pub action_gain: f64,
    /// 生成模型阶数（1..=8）：认知复杂度旋钮，成本 ∝ order。
    pub order: u8,
    /// 高阶项系数 w_2..w_8（对应 v^2..v^8）。线性动力学下学习到 ≈0。
    pub higher: [f64; 7],
}

impl GenerativeModel {
    pub fn new(inertia: f64, action_gain: f64) -> Self {
        Self {
            inertia,
            action_gain,
            order: 1,
            higher: [0.0; 7],
        }
    }

    /// 设定生成模型阶数（认知复杂度旋钮）。
    pub fn with_order(mut self, order: u8) -> Self {
        self.order = order.clamp(1, 8);
        self
    }

    /// 生成预测：给定当前效价 + 动作效应，预测下一效价。
    pub fn predict(&self, current_valence: f64, action_effect: f64) -> f64 {
        self.predict_counted(current_valence, action_effect).0
    }

    /// 实测预测 + 真实操作数（从实际循环逐条计数，非模型公式）。
    /// order=1 → 3 ops（2 乘 + 1 加）；order=k(≥2) → 3 + 1(除) + 3×(k−1) = 3k+1。
    pub fn predict_counted(&self, current_valence: f64, action_effect: f64) -> (f64, u64) {
        let mut ops = 3u64; // inertia*v（乘）+ action_gain*effect（乘）+ 加
        let mut out = self.inertia * current_valence + self.action_gain * action_effect;
        if self.order > 1 {
            ops += 1; // vn = current_valence / 100.0（除）
            // 归一化防高阶项爆掉（|valence| ≤ 100 → vn ∈ [-1,1]）。
            let vn = crate::soma::normalize_valence(current_valence);
            let mut p = vn;
            for i in 2..=self.order as usize {
                p *= vn; // vn^i（乘）
                out += self.higher[i - 2] * p; // 乘 + 加
                ops += 3;
            }
        }
        (out, ops)
    }

    /// 预测误差：实际 − 预测（预测误差 = 自由能的代理）。
    pub fn prediction_error(&self, current_valence: f64, action_effect: f64, actual_next: f64) -> f64 {
        actual_next - self.predict(current_valence, action_effect)
    }

    /// 学习（变分推理）：用预测误差做 delta 规则更新（梯度下降，最小化平方误差）。
    /// 内部会调用 `predict`（用于算预测误差）；计量打点场景请用 `learn_with_prediction` 精确计数。
    pub fn learn(&mut self, current_valence: f64, action_effect: f64, actual_next: f64, lr: f64) {
        let prediction = self.predict(current_valence, action_effect);
        self.learn_with_prediction(current_valence, action_effect, actual_next, lr, prediction);
    }

    /// 用【已算好的预测】做 delta 规则学习（避免内部重复 predict，供计量打点精确计数）。
    pub fn learn_with_prediction(
        &mut self,
        current_valence: f64,
        action_effect: f64,
        actual_next: f64,
        lr: f64,
        prediction: f64,
    ) {
        let err = actual_next - prediction;
        // delta 规则更新 + 参数 clamp：防止非平稳序列下发散（inertia 变负导致符号翻转）。
        self.inertia = (self.inertia + lr * err * current_valence).clamp(0.0, 2.0);
        self.action_gain = (self.action_gain + lr * err * action_effect).clamp(0.0, 2.0);
        // 高阶项学习（归一化 vn，防爆掉；线性动力学下收敛到 ≈0）。
        if self.order > 1 {
            let vn = crate::soma::normalize_valence(current_valence);
            let mut p = vn;
            for i in 2..=self.order as usize {
                p *= vn;
                self.higher[i - 2] = (self.higher[i - 2] + lr * err * p).clamp(-2.0, 2.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::{Rng, SeedableRng};

    /// 预测：模型预测接近真实下一效价（参数正确时）。
    #[test]
    fn model_predicts_next_valence() {
        let model = GenerativeModel::new(0.8, 0.5);
        let predicted = model.predict(10.0, 2.0);
        assert!((predicted - (0.8 * 10.0 + 0.5 * 2.0)).abs() < 1e-9);
    }

    /// 学习：从错误初始参数出发，用预测误差把模型学向真实动力学。
    #[test]
    fn model_learns_dynamics_from_prediction_error() {
        // 真实隐藏动力学：next = 0.8·v + 0.5·a。
        let mut model = GenerativeModel::new(0.0, 0.0); // 错误初始（一无所知）
        let mut rng = StdRng::seed_from_u64(42);
        // 独立随机输入（非时间序列，避免 v 与 a 相关导致参数不可辨识）。
        for _ in 0..8000 {
            let v = rng.gen_range(-5.0..=5.0);
            let a = rng.gen_range(-1.0..=1.0);
            let next = 0.8 * v + 0.5 * a;
            model.learn(v, a, next, 0.01);
        }
        assert!(
            (model.inertia - 0.8).abs() < 0.1,
            "未学到惯性：inertia={}",
            model.inertia
        );
        assert!(
            (model.action_gain - 0.5).abs() < 0.1,
            "未学到动作增益：action_gain={}",
            model.action_gain
        );
    }

    /// 预测误差递减：学习让平均预测误差下降（变分推理的证据）。
    #[test]
    fn prediction_error_decreases_with_learning() {
        let mut model = GenerativeModel::new(0.0, 0.0);
        let mut rng = StdRng::seed_from_u64(7);
        let mut valence = 5.0;

        // 学习前 100 步的平均误差。
        let mut before_sum = 0.0;
        for _ in 0..100 {
            let action = rng.gen_range(-1.0..=1.0);
            let next = 0.7 * valence + 0.3 * action;
            before_sum += model.prediction_error(valence, action, next).abs();
            model.learn(valence, action, next, 0.01);
            valence = next;
        }
        let before_avg = before_sum / 100.0;

        // 学习后 100 步的平均误差。
        let mut after_sum = 0.0;
        for _ in 0..100 {
            let action = rng.gen_range(-1.0..=1.0);
            let next = 0.7 * valence + 0.3 * action;
            after_sum += model.prediction_error(valence, action, next).abs();
            model.learn(valence, action, next, 0.01);
            valence = next;
        }
        let after_avg = after_sum / 100.0;

        assert!(
            after_avg < before_avg,
            "预测误差未递减：before={} after={}",
            before_avg,
            after_avg
        );
    }
}
