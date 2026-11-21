//! 脑子（mind）：会思考、有意图（内部目标由体感派生，带滞后 + 承诺记忆 + 记忆调制）。
//!
//! 本步落地三件事：
//! - **真反馈 + 滞后**：目标由体感有状态派生（历史影响选择）。
//! - **承诺记忆**：深度亏空打断后，重拾中断前的旧目标。
//! - **记忆调制**（P6 的关键：记忆影响行为，打破闸一第②条）：想探索时，若记忆中有
//!   "低效价下探索过"的经历，则更保守（降级稳态）——`recall` 进生产链路，不是死日志。
//! 思想 / 审美 后置；"可遗传"待 evolve 的自复制/谱系。

use crate::aesthetics::{Aesthetics, Experience};
use crate::generative::GenerativeModel;
use crate::memory::{Episode, Memory};
use crate::soma::{Action, EAT_GAIN};
use crate::variational::VariationalInference;

/// 探索下界：探索目标下，效价低于此才放弃探索。
pub const EXPLORE_VALENCE_FLOOR: f64 = -20.0;
/// 深度亏空阈值：效价低于此进入"恢复"（紧急进食恢复）。
pub const RECOVER_VALENCE_FLOOR: f64 = -40.0;
/// 稳态上界（滞后带）：稳态目标只有在效价升破此值才切到探索。
pub const HOMEOSTASIS_HYSTERESIS_HIGH: f64 = 10.0;
/// 恢复上界（滞后带）：恢复目标只有在效价升破此值才回升稳态。
pub const RECOVER_HYSTERESIS_HIGH: f64 = -30.0;
/// 认识论价值尺度：让"好奇度 × 新颖性"能与务实成本（探索消耗）同量纲竞争。
/// 标定：好奇者(λ=0.3)探索消耗 40/新颖 0.9 → 需 SCALE>57.7 才探索；谨慎者(λ=2)消耗 5/新颖 0.2 → 需 SCALE<75.8 才不探索。
pub const EPISTEMIC_SCALE: f64 = 65.0;
/// 元认知惩罚：感知不确定性（后验方差）每单位抬高探索下界的幅度。
/// 不确定（方差大）→ 下界高 → 更保守（别冒险）；确定（方差小）→ 下界回落 → 更大胆。
pub const UNCERTAINTY_PENALTY: f64 = 0.1;
/// 信息增益尺度：感知不确定性每单位放大认识论价值（探索的信息增益）的幅度。
/// 不确定（方差大）→ 探索的信息增益大 → 更倾向探索（认识论觅食）；确定 → 更务实。
/// 标定：需满足①稳态不确定探索/确定休息（scale>0.00166）②深度亏空务实吃（scale<0.00556），取 0.003。
pub const INFO_GAIN_SCALE: f64 = 0.003;

/// 体感信号（体→脑通路产物）：效价 = 能量偏离稳态的符号量。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SomaticSignal {
    pub valence: f64,
}

/// 目标（脑的意图）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Goal {
    /// 恢复稳态：亏空就吃，盈余就休。
    Homeostasis,
    /// 优先探索：轻微亏空也探索。
    Explore,
    /// 紧急恢复：深度亏空，优先进食恢复。
    Recover,
}

/// 探索选择：审美在"新颖 vs 风险"前沿上选出的探索强度。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExploreChoice {
    pub novelty: f64,
    pub risk: f64,
    pub energy_cost: f64,
}

/// 脑子：内部目标由体感有状态派生（带滞后 + 承诺记忆 + 记忆调制 + 前瞻预测 + 审美塑形探索）。
#[derive(Debug, Clone, PartialEq)]
pub struct Mind {
    goal: Goal,
    /// 承诺：深度亏空打断前在追求的目标（中断后恢复）。
    commitment: Option<Goal>,
    /// 记忆流：历史经历（内容特异可检索，且调制行为）。
    memory: Memory,
    /// 上一 tick 的效价（用于思想：计算趋势、前瞻预测）。
    last_valence: Option<f64>,
    /// 上一 tick 的趋势（用于生成模型学习）。
    last_trend: Option<f64>,
    /// 审美：口味（风险厌恶），塑形探索下界。
    aesthetics: Aesthetics,
    /// 生成模型（FEP）：学到的动力学，用于前瞻预测（默认 inertia=1, action_gain=1 = 固定外推）。
    generative: GenerativeModel,
    /// 变分推理（FEP 感知）：从带噪声体感递推推断真实效价（后验信念）。
    variational: VariationalInference,
}

impl Mind {
    /// 以初始目标出生（首个 tick 之前的种子；之后由感知接管）。
    /// 默认审美 = 风险厌恶 0（最冒险）；默认生成模型 = inertia 1 + action_gain 1（= 固定外推 v+trend）；
    /// 默认变分先验 = N(0, 100)，观察噪声 = 1。
    pub fn new(initial: Goal) -> Self {
        Self {
            goal: initial,
            commitment: None,
            memory: Memory::new(64),
            last_valence: None,
            last_trend: None,
            aesthetics: Aesthetics::new(0.0),
            generative: GenerativeModel::new(1.0, 1.0),
            variational: VariationalInference::new(0.0, 100.0, 1.0).with_process_noise(3.0),
        }
    }

    /// 生成模型（观测/测试用）：脑的动力学模型，会随预测误差学习。
    pub fn generative(&self) -> &GenerativeModel {
        &self.generative
    }

    /// 变分感知到的效价（后验均值，从带噪声体感递推推断）。
    pub fn perceived_valence(&self) -> f64 {
        self.variational.belief().mean
    }

    /// 感知不确定性（后验方差，元认知：脑对自己感知的置信度）。
    pub fn perceptual_uncertainty(&self) -> f64 {
        self.variational.belief().variance
    }

    /// 设定审美口味（风险厌恶越高越谨慎、越不敢探索）。
    pub fn with_aesthetics(mut self, aesthetics: Aesthetics) -> Self {
        self.aesthetics = aesthetics;
        self
    }

    /// 记录一段经历（供后续 recall 调制行为）。
    pub fn remember(&mut self, episode: Episode) {
        self.memory.record(episode);
    }

    /// 记忆条数（测试/观测用）。
    pub fn memory_len(&self) -> usize {
        self.memory.len()
    }

    /// 探索下界（审美调制）：风险厌恶越高，下界越高（越不敢在低效价探索）。
    /// λ=0 → 基础下界 `EXPLORE_VALENCE_FLOOR`（-20）；λ 每 +1，下界 +20。
    pub fn explore_floor(&self) -> f64 {
        EXPLORE_VALENCE_FLOOR + self.aesthetics.risk_aversion * 20.0
    }

    /// 元认知探索下界：基础探索下界 + 感知不确定性惩罚。
    /// 不确定（后验方差大）→ 更保守（别冒险）；确定（方差小）→ 更大胆。
    pub fn metacognitive_explore_floor(&self) -> f64 {
        self.explore_floor() + self.perceptual_uncertainty() * UNCERTAINTY_PENALTY
    }

    /// 有状态的真反馈 + 承诺记忆 + 记忆调制 + 前瞻预测 + 变分感知：
    /// 1. 变分感知：从带噪声体感递推推断真实效价（后验均值 = 感知状态）。
    /// 2. 深度亏空 ⇒ 紧急恢复，并记住中断前的承诺。
    /// 3. 脱离深度亏空 ⇒ 先重拾承诺（中断后恢复旧目标）。
    /// 4. 正常 ⇒ 用**预测的感知状态**（思想：趋势外推）带滞后派生；记忆调制（语义查询）。
    /// 目标派生由**感知状态（后验均值）驱动**，而非原始噪声观察——FEP 的"感知→推断→决策"链。
    pub fn perceive(&mut self, signal: &SomaticSignal) {
        let v = signal.valence;

        // 变分感知（FEP）：递推贝叶斯更新，后验均值 = 去噪感知的真实效价。
        self.variational.observe_recursive(v);
        let perceived = self.variational.belief().mean;

        // 思想（前瞻）：基于感知状态追踪趋势。
        let trend = self.last_valence.map_or(0.0, |last| perceived - last);

        // 学习（变分推理）：上一 tick 的预测误差 → 更新生成模型（用感知状态）。
        if let (Some(last_v), Some(last_trend)) = (self.last_valence, self.last_trend) {
            self.generative.learn(last_v, last_trend, perceived, 0.0001);
        }

        // 预测：学到的生成模型预测下一感知状态（默认 inertia=1, action_gain=1 = 外推 perceived+trend）。
        let predicted = self.generative.predict(perceived, trend);

        self.last_valence = Some(perceived);
        self.last_trend = Some(trend);

        // 深度亏空用感知状态（当务之急，不看预测）。
        if perceived < RECOVER_VALENCE_FLOOR {
            if self.goal != Goal::Recover {
                self.commitment = Some(self.goal);
            }
            self.goal = Goal::Recover;
            return;
        }
        if let Some(prior) = self.commitment.take() {
            self.goal = prior;
            return;
        }

        // 用预测的感知状态做目标派生（前瞻，而非只看当前），探索下界由审美 + 元认知塑形。
        let predicted_signal = SomaticSignal { valence: predicted };
        let floor = self.metacognitive_explore_floor();
        let mut goal = Self::derive_goal(self.goal, &predicted_signal, floor);
        // 记忆调制（语义查询）：想探索，但记忆中有"低效价探索过"的危险经历 → 更保守。
        if goal == Goal::Explore {
            if self
                .memory
                .any(|e| e.action == Action::Explore && e.valence < 0.0)
            {
                goal = Goal::Homeostasis;
            }
        }
        self.goal = goal;
    }

    pub fn goal(&self) -> Goal {
        self.goal
    }

    /// 主动推理（FEP 动作选择）：用生成模型预测每个候选动作的下一效价，
    /// 选"预测效价最接近稳态（0）"的动作——最小化期望自由能，不是查表策略。
    /// 探索效应用审美选择的强度（与实际 metabolize 消耗一致）。
    pub fn act_by_inference(&self, current_valence: f64) -> Action {
        let explore_cost = self.choose_explore().energy_cost;
        let options = [
            (Action::Eat, EAT_GAIN),
            (Action::Rest, 0.0),
            (Action::Explore, -explore_cost),
        ];
        options
            .iter()
            .min_by(|(_, e1), (_, e2)| {
                let p1 = self.generative.predict(current_valence, *e1).abs();
                let p2 = self.generative.predict(current_valence, *e2).abs();
                p1.partial_cmp(&p2).unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|(a, _)| *a)
            .unwrap()
    }

    /// 审美塑形探索：在"新颖 vs 风险"前沿（越新越危险越耗能）上用审美评分选探索强度。
    /// 冒险者选高新颖高风险的探索，谨慎者选低新颖低风险的探索。
    pub fn choose_explore(&self) -> ExploreChoice {
        let options = [
            ExploreChoice { novelty: 0.2, risk: 0.1, energy_cost: 5.0 },
            ExploreChoice { novelty: 0.5, risk: 0.5, energy_cost: 20.0 },
            ExploreChoice { novelty: 0.9, risk: 0.9, energy_cost: 40.0 },
        ];
        *options
            .iter()
            .max_by(|a, b| {
                self.aesthetics
                    .judge(&Experience { novelty: a.novelty, risk: a.risk })
                    .partial_cmp(
                        &self.aesthetics.judge(&Experience { novelty: b.novelty, risk: b.risk }),
                    )
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .unwrap()
    }

    /// 期望自由能 G(action) = 务实成本（预测效价偏离稳态）− 好奇度 × 认识论价值（新颖性）。
    /// FEP 的完整形态：脑既求稳（务实）又求新（认识），平衡由好奇度（= 1/(1+风险厌恶)）决定。
    /// 探索效应用审美选择的强度（与实际 metabolize 消耗一致）。
    pub fn expected_free_energy(&self, valence: f64, action: Action) -> f64 {
        let explore_choice = self.choose_explore();
        let effect = match action {
            Action::Eat => EAT_GAIN,
            Action::Rest => 0.0,
            Action::Explore => -explore_choice.energy_cost,
        };
        // 务实成本：预测效价偏离稳态（0）的幅度。
        let pragmatic = self.generative.predict(valence, effect).abs();
        // 认识论价值：探索带来新颖信息，且信息增益随感知不确定性放大（认识论觅食）。
        // 能量安全门：只有盈余（valence ≥ 0）才考虑探索——生存优先，饿的时候务实主导。
        let epistemic = if action == Action::Explore && valence >= 0.0 {
            explore_choice.novelty * (1.0 + self.perceptual_uncertainty() * INFO_GAIN_SCALE)
        } else {
            0.0
        };
        // 好奇度：风险厌恶越低越好奇（认识论价值权重越高）。
        let curiosity = 1.0 / (1.0 + self.aesthetics.risk_aversion);
        pragmatic - curiosity * epistemic * EPISTEMIC_SCALE
    }

    /// 完整主动推理：选期望自由能最低的动作——平衡"稳态务实"与"新颖认识"。
    /// 好奇的脑子在稳态附近仍探索（求新），谨慎的脑子休息（求稳）。
    pub fn act_by_free_energy(&self, valence: f64) -> Action {
        [Action::Eat, Action::Rest, Action::Explore]
            .iter()
            .copied()
            .min_by(|a, b| {
                self.expected_free_energy(valence, *a)
                    .partial_cmp(&self.expected_free_energy(valence, *b))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .unwrap()
    }

    /// 纯函数：由「当前目标 + 效价 + 探索下界」派生下一目标（带滞后带）。
    /// 探索下界由审美塑形（见 `explore_floor`）。
    pub fn derive_goal(current: Goal, signal: &SomaticSignal, explore_floor: f64) -> Goal {
        let v = signal.valence;
        match current {
            Goal::Explore => {
                if v < explore_floor {
                    Goal::Homeostasis
                } else {
                    Goal::Explore
                }
            }
            Goal::Homeostasis => {
                if v < RECOVER_VALENCE_FLOOR {
                    Goal::Recover
                } else if v > HOMEOSTASIS_HYSTERESIS_HIGH {
                    Goal::Explore
                } else {
                    Goal::Homeostasis
                }
            }
            Goal::Recover => {
                if v > RECOVER_HYSTERESIS_HIGH {
                    Goal::Homeostasis
                } else {
                    Goal::Recover
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aesthetics::Aesthetics;

    #[test]
    fn goal_is_copy_and_comparable() {
        let g = Goal::Homeostasis;
        let g2 = g; // Copy
        assert_eq!(g, g2);
        assert_ne!(Goal::Explore, Goal::Recover);
    }

    /// 滞后：探索中，效价 -10（在带内，未跌破 -20）不切换。
    #[test]
    fn hysteresis_prevents_flapping() {
        let mut m = Mind::new(Goal::Explore);
        m.perceive(&SomaticSignal { valence: -10.0 });
        assert_eq!(m.goal(), Goal::Explore);
        m.perceive(&SomaticSignal { valence: -30.0 });
        assert_eq!(m.goal(), Goal::Homeostasis);
    }

    /// 承诺记忆：探索被打断（深度亏空→恢复）后，重拾探索。
    #[test]
    fn commitment_resumes_after_interruption() {
        let mut m = Mind::new(Goal::Explore);
        m.perceive(&SomaticSignal { valence: -50.0 });
        assert_eq!(m.goal(), Goal::Recover);
        m.perceive(&SomaticSignal { valence: -20.0 });
        assert_eq!(m.goal(), Goal::Explore);
    }

    /// 承诺用后即清。
    #[test]
    fn commitment_cleared_after_resume() {
        let mut m = Mind::new(Goal::Explore);
        m.perceive(&SomaticSignal { valence: -50.0 });
        m.perceive(&SomaticSignal { valence: -20.0 });
        assert_eq!(m.goal(), Goal::Explore);
        m.perceive(&SomaticSignal { valence: -50.0 });
        assert_eq!(m.goal(), Goal::Recover);
    }

    /// 记忆调制（记忆影响行为）：有"低效价探索过"的记忆 → 抑制探索，更保守。
    #[test]
    fn memory_modulates_behavior() {
        let mut m = Mind::new(Goal::Explore);
        m.remember(Episode {
            valence: -10.0,
            goal: Goal::Explore,
            action: Action::Explore,
        });
        m.perceive(&SomaticSignal { valence: 20.0 });
        assert_eq!(m.goal(), Goal::Homeostasis); // 被记忆抑制探索

        // 对照：空记忆 → 正常探索。
        let mut m2 = Mind::new(Goal::Explore);
        m2.perceive(&SomaticSignal { valence: 20.0 });
        assert_eq!(m2.goal(), Goal::Explore);
    }

    /// 记忆可遗传（拉马克继承）：子代继承亲代记忆，行为受亲代经历影响（闸一第②条反面）。
    #[test]
    fn memory_is_heritable() {
        // 亲代有"低效价探索过"的记忆。
        let mut parent = Mind::new(Goal::Explore);
        parent.remember(Episode {
            valence: -10.0,
            goal: Goal::Explore,
            action: Action::Explore,
        });

        // 子代继承亲代记忆（克隆）。
        let mut offspring = parent.clone();
        offspring.perceive(&SomaticSignal { valence: 20.0 });
        assert_eq!(offspring.goal(), Goal::Homeostasis); // 被继承记忆抑制探索

        // 对照：无记忆的"野生"子代正常探索。
        let mut naive = Mind::new(Goal::Explore);
        naive.perceive(&SomaticSignal { valence: 20.0 });
        assert_eq!(naive.goal(), Goal::Explore);
    }

    /// 前瞻（思想）：追踪效价趋势，用预测效价提前行动——当前仅 -10（本不该切），
    /// 但趋势 -20 预测 -30 → 提前转稳态。
    #[test]
    fn anticipation_acts_before_deficit() {
        let mut m = Mind::new(Goal::Explore);
        m.perceive(&SomaticSignal { valence: 10.0 }); // 盈余基线
        m.perceive(&SomaticSignal { valence: -10.0 }); // 趋势 -20 → 预测 -30
        // 当前 -10 > -20（探索下界），本该继续探索；但预测 -30 < -20 → 提前转稳态。
        assert_eq!(m.goal(), Goal::Homeostasis);
    }

    /// 生成模型进因果链：默认 = 固定外推（inertia=1, action_gain=1），且随预测误差学习（参数漂移）。
    #[test]
    fn mind_uses_learnable_generative_model() {
        let mut m = Mind::new(Goal::Homeostasis);
        assert_eq!(m.generative().inertia, 1.0);
        assert_eq!(m.generative().action_gain, 1.0);

        // 喂入非纯线性轨迹，模型参数会漂移（学习）。
        let mut v = 20.0;
        for i in 0..100 {
            m.perceive(&SomaticSignal { valence: v });
            v = 0.9 * v + (i % 2) as f64 - 0.5;
        }
        // 模型已从默认(1,1)漂移（说明它学习了）。
        assert!(
            m.generative().inertia != 1.0 || m.generative().action_gain != 1.0,
            "生成模型未学习：inertia={} action_gain={}",
            m.generative().inertia,
            m.generative().action_gain
        );
    }

    /// 主动推理：用生成模型选"预测效价最接近稳态"的动作（最小化期望自由能）。
    #[test]
    fn active_inference_chooses_action_minimizing_predicted_error() {
        let m = Mind::new(Goal::Homeostasis);
        // 亏空（-30）→ 吃（预测 0，最接近稳态）。
        assert_eq!(m.act_by_inference(-30.0), Action::Eat);
        // 盈余（+30）→ 探索（预测 +10，最接近稳态）。
        assert_eq!(m.act_by_inference(30.0), Action::Explore);
    }

    /// 审美塑形探索选择：冒险者（λ=0.3）选高新颖，谨慎者（λ=2）选低新颖。
    #[test]
    fn aesthetics_shapes_explore_choice() {
        let adv = Mind::new(Goal::Homeostasis).with_aesthetics(Aesthetics::new(0.3));
        assert_eq!(adv.choose_explore().novelty, 0.9);

        let caut = Mind::new(Goal::Homeostasis).with_aesthetics(Aesthetics::new(2.0));
        assert_eq!(caut.choose_explore().novelty, 0.2);
    }

    /// 完整期望自由能（务实+认识）：亏空仍吃（务实主导），稳态附近好奇者探索、谨慎者休息。
    #[test]
    fn free_energy_balances_homeostasis_and_novelty() {
        // 好奇的脑子（λ=0.3）：稳态（0）也探索（求新）。
        let curious = Mind::new(Goal::Homeostasis).with_aesthetics(Aesthetics::new(0.3));
        assert_eq!(curious.act_by_free_energy(0.0), Action::Explore);

        // 谨慎的脑子（λ=2）：确定（观察后低不确定性）时稳态休息（求稳）。
        // （不确定时它会探索收集信息——那是"认识论觅食"，见另一个测试。）
        let mut cautious = Mind::new(Goal::Homeostasis).with_aesthetics(Aesthetics::new(2.0));
        for _ in 0..50 {
            cautious.perceive(&SomaticSignal { valence: 10.0 });
        }
        assert_eq!(cautious.act_by_free_energy(0.0), Action::Rest);

        // 两者在深度亏空都吃（务实价值压过认识论价值）。
        assert_eq!(curious.act_by_free_energy(-60.0), Action::Eat);
        assert_eq!(cautious.act_by_free_energy(-60.0), Action::Eat);
    }

    /// 变分感知去噪：带噪声体感下，perceived_valence（后验均值）比原始观察更接近真实。
    #[test]
    fn variational_perception_denoises() {
        let mut m = Mind::new(Goal::Homeostasis);
        let truth = 30.0; // 真实效价固定
        let mut observed_err = 0.0;
        let mut perceived_err = 0.0;
        for i in 0..100 {
            // 确定性噪声 -10..=10。
            let noise = (i % 21) as f64 - 10.0;
            let observed = truth + noise;
            m.perceive(&SomaticSignal { valence: observed });
            observed_err += (observed - truth).abs();
            perceived_err += (m.perceived_valence() - truth).abs();
        }
        assert!(
            perceived_err < observed_err,
            "变分感知应去噪：观察误差 {} > 感知误差 {}",
            observed_err,
            perceived_err
        );
    }

    /// 变分感知降低不确定性：递推观察后感知方差缩小（元认知置信度上升）。
    #[test]
    fn variational_perception_reduces_uncertainty() {
        let mut m = Mind::new(Goal::Homeostasis);
        let initial_var = m.perceptual_uncertainty();
        for _ in 0..50 {
            m.perceive(&SomaticSignal { valence: 10.0 });
        }
        assert!(
            m.perceptual_uncertainty() < initial_var,
            "感知不确定性应降低：{} -> {}",
            initial_var,
            m.perceptual_uncertainty()
        );
    }

    /// 元认知接进决策：不确定（高方差）时探索下界高（保守），确定（低方差）时下界回落（更大胆）。
    #[test]
    fn metacognition_modulates_explore_floor() {
        let mut m = Mind::new(Goal::Homeostasis);
        // 初始：先验方差 100 → 高不确定 → 探索下界高（保守）。
        let initial_floor = m.metacognitive_explore_floor();
        // 观察多次 → 方差缩小 → 低不确定 → 探索下界回落（更大胆）。
        for _ in 0..50 {
            m.perceive(&SomaticSignal { valence: 10.0 });
        }
        let confident_floor = m.metacognitive_explore_floor();
        assert!(
            confident_floor < initial_floor,
            "元认知应让确定时更大胆：{} -> {}",
            initial_floor,
            confident_floor
        );
    }

    /// 认识论觅食：不确定的脑（高方差）稳态探索收集信息，确定的脑（低方差）稳态休息（务实）。
    #[test]
    fn epistemic_foraging_uncertain_mind_explores() {
        // 不确定的谨慎者（λ=2，高方差 100）：稳态探索（探索能降低不确定性）。
        let uncertain = Mind::new(Goal::Homeostasis).with_aesthetics(Aesthetics::new(2.0));
        assert_eq!(uncertain.act_by_free_energy(0.0), Action::Explore);

        // 确定的谨慎者（观察后低方差）：稳态休息（务实）。
        let mut confident = Mind::new(Goal::Homeostasis).with_aesthetics(Aesthetics::new(2.0));
        for _ in 0..50 {
            confident.perceive(&SomaticSignal { valence: 10.0 });
        }
        assert_eq!(confident.act_by_free_energy(0.0), Action::Rest);
    }

    /// 深度亏空（从稳态）进入恢复。
    #[test]
    fn deep_deficit_enters_recover() {
        assert_eq!(
            Mind::derive_goal(Goal::Homeostasis, &SomaticSignal { valence: -50.0 }, EXPLORE_VALENCE_FLOOR),
            Goal::Recover
        );
    }

    /// 审美塑形探索：冒险者（λ=0）低效价仍探索，谨慎者（λ=2）不敢探索。
    #[test]
    fn aesthetics_shapes_exploration() {
        // 冒险者：λ=0，探索下界 = -20，效价 -15 仍探索。
        let mut adv = Mind::new(Goal::Explore).with_aesthetics(Aesthetics::new(0.0));
        adv.perceive(&SomaticSignal { valence: -15.0 });
        assert_eq!(adv.goal(), Goal::Explore);

        // 谨慎者：λ=2，探索下界 = 20，效价 -15 不探索（转稳态）。
        let mut caut = Mind::new(Goal::Explore).with_aesthetics(Aesthetics::new(2.0));
        caut.perceive(&SomaticSignal { valence: -15.0 });
        assert_eq!(caut.goal(), Goal::Homeostasis);
    }

    /// 显著盈余（从稳态）进入探索。
    #[test]
    fn clear_surplus_enters_explore() {
        assert_eq!(
            Mind::derive_goal(Goal::Homeostasis, &SomaticSignal { valence: 20.0 }, EXPLORE_VALENCE_FLOOR),
            Goal::Explore
        );
    }
}
