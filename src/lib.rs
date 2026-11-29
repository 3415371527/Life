//! life —— 赛博智能生命体（Rust 从零重写）
//!
//! 目标（见 docs/NORTH-STAR-v5.md）：
//! 会演化的代谢体 × 会思考的脑子，两者耦合。
//!
//! 模块边界（见 docs/COUPLING-DESIGN.md §9）：
//! - `soma`     代谢体：边界 / 能量 / 死亡 / 自复制 / 代际选择 / 本能通道
//! - `mind`     脑子：内容泛化 / 目标状态 / 审美 / 体感情绪 / 记忆
//! - `coupling` 耦合：体→脑体感总线、脑→体意图总线、消融开关
//!
//! 当前状态：**骨架**。各模块仅有类型占位与契约注释，尚未实现任何可验收性质。
//! 实现须按 RULES-v5：`--test` 全绿 + 红队 + 二路复核。

pub mod soma;
pub mod mind;
pub mod coupling;
pub mod ledger;
pub mod verifier;
pub mod verifier_process;
pub mod memory;
pub mod evolve;
pub mod behavior;
pub mod population;
pub mod qlearning;
pub mod bandit;
pub mod particle_filter;
pub mod cellular_automaton;
pub mod hmm;
pub mod ipd;
pub mod kmeans;
pub mod logistic_regression;
pub mod perceptron;
pub mod simulated_annealing;
pub mod decision_tree;
pub mod naive_bayes;
pub mod pso;
pub mod pid;
pub mod linear_regression;
pub mod gmm;
pub mod differential_evolution;
pub mod reinforce;
pub mod pca;
pub mod actor_critic;
pub mod lsystem;
pub mod aco;
pub mod knn;
pub mod td_lambda;
pub mod rnn;
pub mod reaction_diffusion;
pub mod attention;
pub mod lstm;
pub mod boids;
pub mod edit_distance;
pub mod pathfinding;
pub mod kruskal;
pub mod adaboost;
pub mod learned_agent;
pub mod aesthetics;
pub mod thought;
pub mod generative;
pub mod variational;
pub mod cost_meter;
pub mod alaya;
pub mod snn;
pub mod minecraft_mind;
pub mod game_knowledge;
pub mod consolidation;
pub mod associative;
pub mod pipeline;
pub mod drives;
pub mod explore;
pub mod identity;
pub mod cellflesh;

/// 项目横幅与版本信息（纯描述，不涉及任何"已产生意识"类断言）。
pub const BANNER: &str = "life v0.1.0 · 代谢体 × 脑子（骨架）";

#[cfg(test)]
mod integration_tests {
    use crate::coupling::Coupling;
    use crate::ledger::FoodLedger;
    use crate::mind::Goal;
    use crate::verifier::Verifier;
    use std::collections::HashSet;

    /// 端到端：完整活体（soma + mind + memory + aesthetics + generative）在外部签名收入下
    /// 跑完整 FEP 回路，验证：存活、记忆增长、目标追踪身体、生成模型学习。
    #[test]
    fn full_organism_loop_works() {
        // 1. 外部验证者签发授信（外部可验证收入）。
        let verifier = Verifier::from_seed([11u8; 32]);
        let mut ledger = FoodLedger::new(verifier.verifying_key.clone());
        assert!(ledger.credit(verifier.sign_credit(500.0, 0)));

        // 2. 完整活体：耦合体（默认审美 λ=0、生成模型 inertia=1/action_gain=1）。
        let mut c = Coupling::new(50.0);

        // 3. 跑 200 tick 的完整 FEP 回路（sense → perceive → act → metabolize → remember）。
        let mut goals_seen: HashSet<Goal> = HashSet::new();
        let mut ticks = 0;
        for _ in 0..200 {
            if c.soma.is_dead() {
                break;
            }
            let mut tap = ledger.tap();
            c.step(&mut tap);
            goals_seen.insert(c.mind.goal());
            ticks += 1;
        }

        // 4. 验证活体属性。
        assert!(!c.soma.is_dead(), "活体应在充足食物下存活");
        assert!(ticks > 0);
        assert!(c.mind.memory_len() > 0, "记忆应增长（每 tick 记录经历）");
        assert!(
            goals_seen.len() >= 2,
            "目标应追踪身体（至少两种目标），实际 {}",
            goals_seen.len()
        );
        // 生成模型已学习（参数从默认 1,1 漂移）。
        let inertia = c.mind.generative().inertia;
        let action_gain = c.mind.generative().action_gain;
        assert!(
            inertia != 1.0 || action_gain != 1.0,
            "生成模型应学习，实际 inertia={} action_gain={}",
            inertia,
            action_gain
        );
    }
}
