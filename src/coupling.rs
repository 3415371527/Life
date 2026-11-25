//! 耦合（coupling）：代谢体 × 脑子 的脊梁，是「结合体」的及格线。
//!
//! 统一原理（见 docs/COUPLING-DESIGN.md §5 / FRONTIER-SURVEY.md §1）：
//! 主动推理 FEP —— 体 = 生成模型的稳态先验（能量设定点），脑 = 对隐状态的变分推理；
//! 两条通路是同一个「最小化自由能」原理的两面：
//! - 体→脑（体感上传）：代谢偏离稳态 = 效价（"被感受到的预测误差"）
//! - 脑→体（意图下传）：目标 + 效价 → 代谢动作，把体拉回稳态
//!
//! 闸二及格判据（本模块直接锁定，**闭环功能性**而非配线）：
//! - 两通路俱在：能量被调控到设定点附近（稳态/生存）。
//! - 任一消融：调控崩溃——能量掉到本能地板（饿不死但不再回到设定点）。
//! 本能通道（`soma::Soma::metabolize` 内部强制）是不可删的生存下界，保证"慢饿不死"，
//! 但不保证抗致命一击、极端环境或衰老（见 soma 测试）。

use crate::ledger::FoodTap;
use crate::memory::Episode;
use crate::mind::{Goal, Mind, SomaticSignal, EXPLORE_VALENCE_FLOOR};
use crate::snn::LifNeuron;
use crate::soma::{Action, Soma, HOMEOSTATIC_SETPOINT};

/// SNN 体感编码（§4.1）：效价 → 亚阈值电流 → spike train → **首脉冲时延**（时间码）。
/// 幅度由首脉冲时延决定（越强越早 → 幅度越大），是**非线性**的时间编码，非保号饱和。
fn snn_encode(valence: f64) -> f64 {
    let current = crate::soma::normalize_valence(valence.abs()); // 亚阈值电流（<1），靠累积触发
    let mut neuron = LifNeuron::new(1.0, 0.0, 0);
    let latency = (0..100).find(|_| neuron.step(current).is_some());
    let magnitude = match latency {
        Some(t) => 100.0 / (1.0 + t as f64), // 首脉冲时延 → 幅度（时间码，非线性）
        None => 0.0,
    };
    if valence >= 0.0 {
        magnitude
    } else {
        -magnitude
    }
}

/// 体→脑通路：把代谢状态翻译成体感信号。
pub trait SomaToMind {
    fn sense(&self, soma: &Soma) -> SomaticSignal;
}

/// 脑→体通路：把目标 + 体感翻译成代谢动作。
pub trait MindToSoma {
    fn act(&self, goal: Goal, signal: &SomaticSignal) -> Action;
}

/// 默认体→脑：效价 = 能量 - 设定点（偏离即感受，符号即情绪）。
#[derive(Debug, Clone, Copy, Default)]
pub struct HomeostaticSense;

impl SomaToMind for HomeostaticSense {
    fn sense(&self, soma: &Soma) -> SomaticSignal {
        SomaticSignal {
            valence: soma.energy() - HOMEOSTATIC_SETPOINT,
        }
    }
}

/// 默认脑→体：按目标 + 效价选择动作。
#[derive(Debug, Clone, Copy, Default)]
pub struct HomeostaticAct;

impl MindToSoma for HomeostaticAct {
    fn act(&self, goal: Goal, signal: &SomaticSignal) -> Action {
        match goal {
            Goal::Homeostasis => {
                if signal.valence < 0.0 {
                    Action::Eat
                } else {
                    Action::Rest
                }
            }
            Goal::Explore => {
                if signal.valence >= EXPLORE_VALENCE_FLOOR {
                    Action::Explore
                } else {
                    Action::Eat
                }
            }
            Goal::Recover => {
                // 紧急恢复：深度亏空，优先进食恢复（不探索）。
                Action::Eat
            }
        }
    }
}

/// 耦合体：两条通路 + 消融开关 + FEP 感知-行动回路。
///
/// 消融开关是闸二的判据载体：
/// - `ablate_soma_to_mind = true` ⇒ 体感信号被恒值替代（切断体→脑）。
/// - `ablate_mind_to_soma = true` ⇒ 脑的动作被恒值 `Rest` 替代（切断脑→体）。
/// 本能门**不可消融**：下沉在 `Soma::metabolize` 内部（见 `soma`），濒死时覆盖上面的动作。
#[derive(Debug, Clone)]
pub struct Coupling<S: SomaToMind = HomeostaticSense, M: MindToSoma = HomeostaticAct> {
    pub soma: Soma,
    /// 脑子：内部目标由体感派生（真反馈 + 承诺记忆 + 记忆调制）。
    pub mind: Mind,
    sense: S,
    act: M,
    pub ablate_soma_to_mind: bool,
    pub ablate_mind_to_soma: bool,
    /// 是否用主动推理（模型驱动动作，System 2）替代策略查表（System 1）。
    /// 默认 false = 策略；true = `mind.act_by_inference` 选动作。
    pub use_inference: bool,
    /// 是否用完整 FEP（System 3）：`mind.act_by_free_energy` 选动作——
    /// 务实价值 + 认识论价值 + 元认知 + 认识论觅食，完整自由能最小化。优先于 use_inference。
    pub use_full_fep: bool,
    /// 每 tick 代谢衰减（会饿）：即使不动也持续掉能量。
    pub metabolism_decay: f64,
    /// 感知噪声幅度：organism 感知的是带噪声的体感（0 = 无噪声，精确感知）。
    /// 变分感知（mind.variational）会去噪，体现 FEP"从噪声推断真实状态"。
    pub sense_noise: f64,
    /// 是否用 SNN 体感编码（§4.1）：效价 → 电流 → spike train → 发放率。默认关（原标量路径）。
    pub use_snn: bool,
    /// 动作覆盖（识别层调制）：Some(a) = 本步强制 a（覆盖脑动作，但仍受本能门约束）。
    /// 供 pipeline 把 `associative.orient`（学到的危险→保守）注入决策。用完即清。
    pub action_override: Option<Action>,
}

impl Default for Coupling<HomeostaticSense, HomeostaticAct> {
    fn default() -> Self {
        Self {
            soma: Soma::new(HOMEOSTATIC_SETPOINT),
            mind: Mind::new(Goal::Homeostasis),
            sense: HomeostaticSense,
            act: HomeostaticAct,
            ablate_soma_to_mind: false,
            ablate_mind_to_soma: false,
            use_inference: false,
            use_full_fep: false,
            metabolism_decay: 1.0,
            sense_noise: 0.0,
            use_snn: false,
            action_override: None,
        }
    }
}

impl Coupling<HomeostaticSense, HomeostaticAct> {
    pub fn new(energy: f64) -> Self {
        Self {
            soma: Soma::new(energy),
            ..Self::default()
        }
    }

    /// 种下初始目标（首个 tick 之前的种子；之后由感知 `perceive` 接管）。
    pub fn with_goal(mut self, goal: Goal) -> Self {
        self.mind = Mind::new(goal);
        self
    }
}

impl<S: SomaToMind, M: MindToSoma> Coupling<S, M> {
    /// FEP 一步：体→脑（sense）→ **真反馈（perceive）** → 脑→体（act）→ 代谢更新。
    ///
    /// 参数 `food` 是外部账本的取食能力（`FoodTap`）——organism 只能消费，不能授信。
    /// 返回 `(脑实际收到的体感, 实际生效的动作)`。
    /// - 消融体→脑时体感恒为 0 效价（脑"感受不到"饥饱），`perceive` 因此也失真——目标不再追踪身体。
    /// - 消融脑→体时脑的动作恒为 `Rest`。
    /// - **本能门不在本层**：它下沉在 `Soma::metabolize` 内部（能量变更唯一入口）强制执行。
    /// - 已死时 no-op。
    pub fn step(&mut self, food: &mut FoodTap) -> (SomaticSignal, Action) {
        if self.soma.is_dead() {
            return (SomaticSignal { valence: 0.0 }, Action::Rest);
        }

        // 1. 体→脑：体感上传（可被消融 + 可加感知噪声）。
        let raw = self.sense.sense(&self.soma);
        let mut signal = if self.ablate_soma_to_mind {
            SomaticSignal { valence: 0.0 }
        } else {
            raw
        };
        // 感知噪声：organism 感知的是带噪声的体感（变分感知会去噪）。
        if self.sense_noise > 0.0 {
            let noise = self.sense_noise * (self.soma.age() as f64 * 0.7).sin();
            signal.valence += noise;
        }
        // SNN 体感编码（§4.1）：效价 → 电流 → spike train → 发放率（默认关，原标量路径）。
        if self.use_snn {
            signal.valence = snn_encode(signal.valence);
        }

        // 1.5 真反馈：内部目标由体感派生（代谢状态 → 目标，闭环）。
        self.mind.perceive(&signal);

        // 2. 脑→体：意图下传（可被消融）。
        //    - 默认（System 1）：策略查表，用派生目标。
        //    - use_inference（System 2）：主动推理，模型选动作（最小化预测误差）。
        let brain_action = if self.ablate_mind_to_soma {
            Action::Rest
        } else if self.use_full_fep {
            // 完整 FEP（System 3）：务实+认识+元认知+认识论觅食，用去噪后验均值。
            self.mind.act_by_free_energy(self.mind.perceived_valence())
        } else if self.use_inference {
            // 主动推理用去噪后的感知（后验均值），而非带噪声的原始体感。
            self.mind.act_by_inference(self.mind.perceived_valence())
        } else {
            self.act.act(self.mind.goal(), &signal)
        };

        // 识别层调制：action_override 覆盖脑动作（用完即清）。本能门仍在 metabolize 内强制，
        // 所以即使被强制 Rest，濒死时仍会被 metabolize 内的本能门拉去吃（生存优先不被识别覆盖）。
        let brain_action = self.action_override.take().unwrap_or(brain_action);

        // 审美塑形探索：探索时，探索能量消耗由审美选择的强度决定（非固定 EXPLORE_COST）。
        if brain_action == Action::Explore {
            let choice = self.mind.choose_explore();
            self.soma.set_explore_cost(choice.energy_cost);
        }

        // 3. 代谢更新：本能门在 metabolize 内部强制（不可删），返回实际生效动作。
        //    进食从外部食物账本取食（无免费能量）。
        let effective = self.soma.metabolize(brain_action, self.metabolism_decay, food);

        // 4. 记忆：记录本 tick 的经历（供 mind 后续 recall 调制行为）。
        self.mind.remember(Episode {
            stimulus_id: 0,
            valence: signal.valence,
            goal: self.mind.goal(),
            action: effective,
            next_valence: self.soma.energy() - HOMEOSTATIC_SETPOINT,
        });

        (signal, effective)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aesthetics::Aesthetics;
    use crate::ledger::test_funded;

    /// 闸二 · 体→脑通路存在：扰动代谢 → 动作按预测变（亏空吃、盈余探索）。
    #[test]
    fn soma_to_mind_channel_changes_action_with_energy() {
        let mut deficit = Coupling::new(50.0);
        let mut l1 = test_funded(100.0);
        let (_, a_deficit) = deficit.step(&mut l1.tap());
        assert_eq!(a_deficit, Action::Eat);

        let mut surplus = Coupling::new(150.0);
        let mut l2 = test_funded(0.0);
        let (_, a_surplus) = surplus.step(&mut l2.tap());
        assert_eq!(a_surplus, Action::Explore);
    }

    /// 真反馈：内部目标由体感派生——盈余→探索，深度亏空→保守。
    #[test]
    fn goal_is_derived_from_perception() {
        let mut surplus = Coupling::new(150.0);
        let mut l1 = test_funded(0.0);
        surplus.step(&mut l1.tap());
        assert_eq!(surplus.mind.goal(), Goal::Explore);

        let mut deficit = Coupling::new(50.0);
        let mut l2 = test_funded(100.0);
        deficit.step(&mut l2.tap());
        assert_eq!(deficit.mind.goal(), Goal::Recover);
    }

    /// 闸二 · 体→脑消融：切断后，扰动代谢不再改变动作（体感失真 → 恒探索）。
    #[test]
    fn soma_to_mind_ablation_erases_energy_effect() {
        let mut deficit = Coupling::new(50.0);
        deficit.ablate_soma_to_mind = true;
        let mut l1 = test_funded(0.0);
        let (_, a_deficit) = deficit.step(&mut l1.tap());

        let mut surplus = Coupling::new(150.0);
        surplus.ablate_soma_to_mind = true;
        let mut l2 = test_funded(0.0);
        let (_, a_surplus) = surplus.step(&mut l2.tap());

        assert_eq!(a_deficit, a_surplus);
        assert_eq!(a_deficit, Action::Rest);
    }

    /// 脑→体策略（纯函数）：三个目标在同一体感（盈余 +20）下两两可区分。
    #[test]
    fn policy_three_goals_are_distinct() {
        let act = HomeostaticAct;
        let s = SomaticSignal { valence: 20.0 };
        assert_eq!(act.act(Goal::Homeostasis, &s), Action::Rest);
        assert_eq!(act.act(Goal::Explore, &s), Action::Explore);
        assert_eq!(act.act(Goal::Recover, &s), Action::Eat);
    }

    /// 闸二 · 脑→体消融：切断后，动作恒 Rest（不管派生目标如何）。
    #[test]
    fn mind_to_soma_ablation_forces_rest() {
        let mut c = Coupling::new(90.0);
        c.ablate_mind_to_soma = true;
        let mut l = test_funded(0.0);
        let (_, a) = c.step(&mut l.tap());
        assert_eq!(a, Action::Rest);
    }

    /// 闸二 · 闭环调控（真耦合证据）：两通路俱在时，能量被调控到设定点附近。
    #[test]
    fn closed_loop_regulates_when_both_channels_intact() {
        let mut c = Coupling::new(40.0);
        let mut ledger = test_funded(10_000.0);
        let mut saw_below = false;
        let mut saw_above = false;
        for _ in 0..200 {
            let mut tap = ledger.tap();
            c.step(&mut tap);
            let e = c.soma.energy();
            assert!(e > 0.0, "调控失败：饿死");
            assert!(e <= 200.0, "能量越界");
            if e < HOMEOSTATIC_SETPOINT {
                saw_below = true;
            }
            if e > HOMEOSTATIC_SETPOINT {
                saw_above = true;
            }
        }
        assert!(!c.soma.is_dead(), "两通路俱在仍饿死");
        assert!(saw_below && saw_above, "未出现穿越设定点的稳态振荡");
    }

    /// 闸二 · 消融体→脑 ⇒ 失去调控：脑感受不到亏空，目标恒探索，能量掉到本能地板。
    #[test]
    fn ablate_soma_to_mind_loses_regulation() {
        let mut c = Coupling::new(40.0);
        c.ablate_soma_to_mind = true;
        let mut ledger = test_funded(10_000.0);
        let mut max_energy = 0.0_f64;
        for _ in 0..200 {
            let mut tap = ledger.tap();
            c.step(&mut tap);
            max_energy = max_energy.max(c.soma.energy());
        }
        assert!(!c.soma.is_dead(), "本能未兜底：切断体→脑后饿死");
        assert!(max_energy < HOMEOSTATIC_SETPOINT, "切断体→脑仍被调控到设定点");
    }

    /// 闸二 · 消融脑→体 ⇒ 失去调控：脑无法下令，靠本能苟活于地板，回不到设定点。
    #[test]
    fn ablate_mind_to_soma_loses_regulation() {
        let mut c = Coupling::new(40.0);
        c.ablate_mind_to_soma = true;
        let mut ledger = test_funded(10_000.0);
        let mut max_energy = 0.0_f64;
        for _ in 0..200 {
            let mut tap = ledger.tap();
            c.step(&mut tap);
            max_energy = max_energy.max(c.soma.energy());
        }
        assert!(!c.soma.is_dead(), "本能未兜底：切断脑→体后饿死");
        assert!(max_energy < HOMEOSTATIC_SETPOINT, "切断脑→体仍被调控到设定点");
    }

    /// 本能覆盖脑：脑被消融（恒 Rest）且濒死时，本能强制进食。
    #[test]
    fn instinct_overrides_ablated_brain_near_death() {
        let mut c = Coupling::new(20.0);
        c.ablate_mind_to_soma = true;
        let mut ledger = test_funded(100.0);
        let (_, action) = c.step(&mut ledger.tap());
        // 脑被消融 → 本该 Rest；本能（20 < 25）强制 Eat。
        assert_eq!(action, Action::Eat);
    }

    /// 记忆流：每 tick 记录经历到 mind 的记忆。
    #[test]
    fn memory_records_episodes() {
        let mut c = Coupling::new(40.0);
        let mut ledger = test_funded(1000.0);
        for _ in 0..10 {
            let mut tap = ledger.tap();
            c.step(&mut tap);
        }
        assert_eq!(c.mind.memory_len(), 10);
    }

    /// 主动推理路径：use_inference=true 时，organism 用模型选动作，仍能稳态调控（存活 + 能量收敛设定点附近）。
    #[test]
    fn active_inference_path_regulates() {
        let mut c = Coupling::new(40.0);
        c.use_inference = true;
        let mut ledger = test_funded(10_000.0);
        for _ in 0..200 {
            let mut tap = ledger.tap();
            c.step(&mut tap);
            if c.soma.is_dead() {
                break;
            }
        }
        assert!(!c.soma.is_dead(), "主动推理应能存活");
        // 稳态调控：能量收敛到设定点附近（|效价| ≤ 30）。
        let valence = c.soma.energy() - HOMEOSTATIC_SETPOINT;
        assert!(
            valence.abs() <= 30.0,
            "主动推理应把能量调到设定点附近，实际效价 {}",
            valence
        );
    }

    /// 审美塑形探索接进 metabolize：探索时 soma 的探索消耗 = 审美选择的强度（非固定 EXPLORE_COST）。
    #[test]
    fn explore_cost_wired_from_aesthetics() {
        // 谨慎者（λ=2）：低强度探索（energy_cost 5），探索下界 20（需效价 > 20）。
        let mut caut = Coupling::new(130.0); // 效价 30 > 20 → 探索
        caut = caut.with_goal(Goal::Explore);
        caut.mind = caut.mind.with_aesthetics(Aesthetics::new(2.0));

        let mut ledger = test_funded(1000.0);
        let (_, act) = caut.step(&mut ledger.tap());
        assert_eq!(act, Action::Explore);
        // 探索能量消耗被设为谨慎者的低强度（5），而非默认 EXPLORE_COST（20）。
        assert_eq!(caut.soma.explore_cost(), 5.0);

        // 冒险者（λ=0.3）：高强度探索（energy_cost 40），探索下界 -14（效价 30 > -14 → 探索）。
        let mut adv = Coupling::new(130.0);
        adv = adv.with_goal(Goal::Explore);
        adv.mind = adv.mind.with_aesthetics(Aesthetics::new(0.3));
        let mut ledger2 = test_funded(1000.0);
        adv.step(&mut ledger2.tap());
        assert_eq!(adv.soma.explore_cost(), 40.0);
    }

    /// 端到端：带噪声感知的完整活体，变分感知去噪让它仍能稳态调控。
    #[test]
    fn noisy_perception_full_organism_regulates() {
        let mut c = Coupling::new(40.0);
        c.use_inference = true;
        c.sense_noise = 10.0; // 感知噪声 ±10
        let mut ledger = test_funded(10_000.0);
        for _ in 0..300 {
            let mut tap = ledger.tap();
            c.step(&mut tap);
            if c.soma.is_dead() {
                break;
            }
        }
        assert!(!c.soma.is_dead(), "带噪声感知的活体应存活");
        let valence = c.soma.energy() - HOMEOSTATIC_SETPOINT;
        assert!(
            valence.abs() <= 40.0,
            "带噪声感知仍应稳态调控，实际效价 {}",
            valence
        );
    }

    /// 完整 FEP 模式：act_by_free_energy（务实+认识+元认知+认识论觅食）驱动 organism，仍能稳态调控。
    /// 用平衡审美（λ=1）：无限好奇（λ=0）会因高探索强度（40）过度探索耗竭（认识论觅食的诚实涌现）。
    #[test]
    fn full_fep_path_regulates() {
        let mut c = Coupling::new(40.0);
        c.use_full_fep = true;
        c.mind = c.mind.with_aesthetics(Aesthetics::new(1.0));
        let mut ledger = test_funded(10_000.0);
        for _ in 0..300 {
            let mut tap = ledger.tap();
            c.step(&mut tap);
            if c.soma.is_dead() {
                break;
            }
        }
        assert!(!c.soma.is_dead(), "完整 FEP 应存活");
        let valence = c.soma.energy() - HOMEOSTATIC_SETPOINT;
        assert!(
            valence.abs() <= 40.0,
            "完整 FEP 应稳态调控，实际效价 {}",
            valence
        );
    }

    /// SNN 体感编码接进回路（§4.1）：use_snn=true 时 organism 仍稳态调控（存活 + 能量收敛设定点附近）。
    #[test]
    fn snn_encoding_path_regulates() {
        let mut c = Coupling::new(40.0);
        c.use_snn = true;
        let mut ledger = test_funded(10_000.0);
        for _ in 0..200 {
            let mut tap = ledger.tap();
            c.step(&mut tap);
            if c.soma.is_dead() {
                break;
            }
        }
        assert!(!c.soma.is_dead(), "SNN 编码应能存活");
        let valence = c.soma.energy() - HOMEOSTATIC_SETPOINT;
        assert!(
            valence.abs() <= 40.0,
            "SNN 编码应稳态调控，实际效价 {}",
            valence
        );
    }

    /// 时间码：snn_encode 用首脉冲时延（非线性时间码），非保号线性/饱和映射。
    #[test]
    fn snn_encoding_uses_first_spike_latency() {
        // 单调：强刺激（幅度大）→ 编码幅度更大。
        assert!(snn_encode(80.0) > snn_encode(20.0));
        // 非线性时间码：编码幅度不是 |valence| 的恒等/线性放缩（80 → 50，非 80）。
        let strong = snn_encode(80.0);
        assert!(
            strong < 80.0,
            "时间码应非线性（80 饱和到 {strong}，非恒等 80）"
        );
        // 零效价 → 零电流 → 无脉冲 → 零幅度。
        assert_eq!(snn_encode(0.0), 0.0);
        // 符号保持。
        assert!(snn_encode(-50.0) < 0.0);
    }
}
