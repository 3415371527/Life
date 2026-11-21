//! 思想（thought）：内部内容泛化——干预内部表示 → ≥2 个独立输出通道协同变化，
//! 且在未见组合上成立。
//!
//! 对应 NORTH-STAR §2-1：把"思想"弱化为可测的**内部内容泛化**，**不等于主观体验**。
//! 判据（Fedorov 式的可证伪代理）：
//! 1. 存在**内部表示**（隐状态：预测效价 + 不确定度），不是目标/动作本身。
//! 2. 干预内部表示 → **≥2 个独立输出通道协同变化**（动作信号、情绪效价）。
//! 3. **泛化**：投影是解析函数（外推公式），非查表——对任意未见输入都成立。
//!
//! 这是 FEP"脑 = 对隐状态的变分推理"的最小落地：脑预测未来效价，预测驱动动作与情绪。

/// 内部表示（思想）：脑对"未来效价"的隐预测 + 预测不确定度（元认知）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Thought {
    /// 预测的未来效价（隐变量，不直接输出）。
    pub predicted_valence: f64,
    /// 预测不确定度（越大越不确定）。
    pub uncertainty: f64,
}

/// 思想的投影：两个独立输出通道。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThoughtProjection {
    /// 通道 1：动作信号（预测效价高 → 探索，低 → 进食）。
    pub action_valence: f64,
    /// 通道 2：情绪效价（预测效价 − 不确定度：越不确定越焦虑/负情绪）。
    pub affect: f64,
}

impl Thought {
    /// 从当前效价 + 趋势生成内部预测（**泛化**：线性外推，非查表）。
    pub fn think(current_valence: f64, valence_trend: f64) -> Thought {
        Thought {
            predicted_valence: current_valence + valence_trend,
            uncertainty: valence_trend.abs(),
        }
    }

    /// 投影到两个独立输出通道。
    /// 两通道都依赖共享内部表示 `predicted_valence`（协同变化），
    /// 但 `affect` 额外受 `uncertainty` 调制（通道独立，非同一值拷贝）。
    pub fn project(&self) -> ThoughtProjection {
        ThoughtProjection {
            action_valence: self.predicted_valence,
            affect: self.predicted_valence - self.uncertainty,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 判据 2：干预共享内部表示（预测效价）→ 两个输出通道都变（协同）。
    #[test]
    fn intervention_covaries_two_channels() {
        let p_deficit = Thought::think(-30.0, 5.0).project();
        let p_surplus = Thought::think(30.0, 5.0).project();

        // 共享内部表示变化 → 两通道都变。
        assert_ne!(p_deficit.action_valence, p_surplus.action_valence);
        assert_ne!(p_deficit.affect, p_surplus.affect);

        // 协同方向：预测亏空 → 动作信号为负（想吃）+ 情绪更负。
        assert!(p_deficit.action_valence < 0.0);
        assert!(p_surplus.action_valence > 0.0);
    }

    /// 判据 2 的独立性：两通道不是同一值的拷贝，不确定度只调制情绪通道。
    #[test]
    fn channels_are_independent_not_duplicate() {
        let t = Thought {
            predicted_valence: 10.0,
            uncertainty: 50.0,
        };
        let p = t.project();
        // 动作通道 = 预测效价（10），情绪通道 = 10 - 50 = -40（焦虑）。独立。
        assert_eq!(p.action_valence, 10.0);
        assert_eq!(p.affect, -40.0);
        assert_ne!(p.action_valence, p.affect);
    }

    /// 判据 3：泛化——解析函数对未见（极端）组合仍给出正确结果，非查表。
    #[test]
    fn generalizes_to_unseen_inputs() {
        let t = Thought::think(1000.0, -100.0);
        assert_eq!(t.predicted_valence, 900.0);
        assert_eq!(t.uncertainty, 100.0);
    }

    /// 元认知：不确定度越高，情绪越焦虑（同一预测下）。
    #[test]
    fn uncertainty_raises_anxiety() {
        let calm = Thought {
            predicted_valence: 0.0,
            uncertainty: 0.0,
        };
        let anxious = Thought {
            predicted_valence: 0.0,
            uncertainty: 50.0,
        };
        assert!(anxious.project().affect < calm.project().affect);
    }
}
