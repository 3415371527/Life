//! 一条线（pipeline）：把所有模块串成一条运作线。
//!
//! 每步 = FEP 回路（soma+mind+memory+alaya+snn，走 `coupling.step` 完整自由能）
//!       → 联想学习（`associative.learn`：这个刺激 → 后果）
//!       → 记忆巩固（`consolidator.recall`：回忆→SNN 脉冲→alaya 熏习→level 升级）
//!       → 识别产出（`associative.orient`：动作倾向，供身体层调制动作）。
//!
//! 这是「各线各模块耦合成一条线运作」的落点：一条 `step` 同时驱动
//! soma / mind / memory / alaya / associative / consolidation / snn，不再各自为政。

use std::collections::HashMap;

use rand::rngs::StdRng;
use rand::SeedableRng;

use crate::associative::{Associative, Orientation};
use crate::aesthetics::Aesthetics;
use crate::consolidation::{Consolidator, MemoryItem};
use crate::coupling::Coupling;
use crate::evolve::{funded_ledger, Genome};
use crate::explore::AdaptiveExplorer;
use crate::ledger::FoodTap;
use crate::soma::{Action, HOMEOSTATIC_SETPOINT};

/// 一条线：完整活体的所有模块句柄 + 共享脑 + 自适应探索 + 可遗传基因组。
pub struct Pipeline {
    pub coupling: Coupling,
    /// 共享脑（方向 2：associative + consolidation + items，跨身体共享）。
    pub brain: SharedBrain,
    /// 自适应探索（方向 5：探索边界从后果学）。
    pub explorer: AdaptiveExplorer,
    /// 可遗传基因组（方向 4：fitness + reproduce，Baldwin 接这条线）。
    pub genome: Genome,
}

/// 共享脑（方向 2「跨身体状态共享」）：一个生命（AYANE）的潜伏状态，
/// 被多个身体（2D、Minecraft）共同喂 outcome 和读取预测。
/// 同一生命两个身体共享一个脑，不是各自一个脑——一个身体学到的身份联想，另一个身体读得到。
pub struct SharedBrain {
    pub associative: Associative,
    pub consolidator: Consolidator,
    pub items: HashMap<u32, MemoryItem>,
}

impl SharedBrain {
    pub fn new() -> Self {
        Self {
            associative: Associative::new(0.5),
            consolidator: Consolidator::new(),
            items: HashMap::new(),
        }
    }

    /// 一个身体喂入「碰到X → 后果」：联想学习 + 记忆巩固（回忆→SNN→alaya→level）。
    pub fn feed(&mut self, stimulus_id: u32, outcome: f64, valence: f64, action: Action) {
        self.associative.learn(stimulus_id, outcome.clamp(-1.0, 1.0));
        let item = self
            .items
            .entry(stimulus_id)
            .or_insert_with(|| MemoryItem::new(stimulus_id, valence, action, outcome));
        self.consolidator.recall(item, valence);
    }

    /// 一个身体读取「这个刺激预测什么 → 动作倾向」。
    pub fn orient(&self, stimulus_id: u32) -> Orientation {
        self.associative.orient(stimulus_id)
    }

    /// 泛化 orient（方向 6）：未见过的新刺激按相似度加权预测 → 动作倾向。
    pub fn orient_generalized(
        &self,
        stimulus_id: u32,
        similarity: impl Fn(u32, u32) -> f64,
    ) -> Orientation {
        let v = self.associative.predict_generalized(stimulus_id, similarity);
        if v < -0.1 {
            Orientation::Avoid
        } else if v > 0.1 {
            Orientation::Approach
        } else {
            Orientation::Neutral
        }
    }

    /// 只做联想学习（不巩固）——供 mind_server 这类「只有 outcome、没有完整 Episode」的身体喂。
    pub fn learn(&mut self, stimulus_id: u32, outcome: f64) {
        self.associative.learn(stimulus_id, outcome.clamp(-1.0, 1.0));
    }
}

impl Pipeline {
    pub fn new(energy: f64) -> Self {
        Self::with_genome(energy, Genome::new(1.0, 10.0))
    }

    /// 指定基因组构造：基因组发育成表型（代谢衰减/本能阈值/认知复杂度）并接进 coupling。
    pub fn with_genome(energy: f64, genome: Genome) -> Self {
        let pheno = genome.develop();
        let mut coupling = Coupling::new(energy);
        coupling.metabolism_decay = pheno.metabolism_decay;
        coupling.soma.modulate_instinct(pheno.instinct_threshold);
        // 完整 FEP（act_by_free_energy，含 mind.alaya bias 进决策）+ 风险厌恶审美（λ=2）。
        // λ=2 使好奇度 = 1/(1+2) ≈ 0.33，避免默认 λ=0 的满好奇导致盈余时探索过频、把 soma 拖死。
        coupling.mind = coupling
            .mind
            .with_aesthetics(Aesthetics::new(2.0))
            .with_generative_order(pheno.generative_order);
        coupling.use_full_fep = true;
        Self {
            coupling,
            brain: SharedBrain::new(),
            explorer: AdaptiveExplorer::new(0.1),
            genome,
        }
    }

    /// 适应度 = 存活 tick 数（跑完整一条线 loop，含 associative/consolidation）。
    /// 这是 evolve 代际选择的目标——基因组决定表型，表型决定存活。
    pub fn fitness(&mut self, food_supply: f64, max_ticks: u64) -> u64 {
        let mut ledger = funded_ledger(food_supply);
        let mut ticks = 0;
        for _ in 0..max_ticks {
            if self.coupling.soma.is_dead() {
                break;
            }
            let mut tap = ledger.tap();
            self.step(0, &mut tap); // stimulus 0 = 无特定刺激
            ticks += 1;
        }
        ticks
    }

    /// 繁殖：基因组真随机变异 → 子代（可遗传基因，evolve 的代际进化靠这个接进一条线）。
    pub fn reproduce(&self, seed: u64, delta: f64) -> Pipeline {
        let mut rng = StdRng::seed_from_u64(seed);
        let child_genome = self.genome.mutate(&mut rng, delta);
        Pipeline::with_genome(50.0, child_genome)
    }

    /// 门控仲裁（codex 缺口4）：显式优先级——识别到的危险(Avoid) > 学到探索有害(!should_explore) > 正常 FEP。
    /// 返回 Some(动作) = 门控覆盖；None = 交给 FEP 决策。
    pub fn gate(&self, orient: Orientation) -> Option<Action> {
        if orient == Orientation::Avoid {
            return Some(Action::Rest); // 危险最高优先：逃（生存优先不被探索/好奇覆盖）
        }
        if !self.explorer.should_explore() {
            return Some(Action::Rest); // 学到探索有害：停
        }
        None
    }

    /// 一步一条线。返回 `(动作, 体感效价, 识别产出=动作倾向)`。
    ///
    /// - 动作：`coupling.step` 用完整 FEP 选出（soma/mind/memory/alaya/snn 都参与）。
    /// - 体感效价：体→脑的体感信号（供身体层读情绪）。
    /// - 动作倾向：`associative.orient(stimulus_id)`——身体层拿它调制动作（Minecraft 的
    ///   `decide_oriented` 已这么做；这里产出这个信号，不硬塞进 `coupling.step` 内部）。
    pub fn step(&mut self, stimulus_id: u32, food: &mut FoodTap) -> (Action, f64, Orientation) {
        // 方向 6：泛化预测（未见过的新刺激按相似度泛化，默认数值距离相似度）。
        let similarity = |x: u32, y: u32| 1.0 / (1.0 + (x as i64 - y as i64).abs() as f64);
        let orient = self.brain.orient_generalized(stimulus_id, similarity);

        // 门控仲裁（codex 缺口4）：显式优先级——识别到的危险(Avoid) > 学到探索有害(!should_explore) > 正常 FEP。
        if let Some(gated) = self.gate(orient) {
            self.coupling.action_override = Some(gated);
        }

        // FEP 回路（方向 4 的 Baldwin：use_full_fep 让 alaya 进决策）。
        let (signal, action) = self.coupling.step(food);
        let valence = signal.valence;
        let next_valence = self.coupling.soma.energy() - HOMEOSTATIC_SETPOINT;

        // 方向 1 + 2：喂共享脑（联想学习 + 记忆巩固：回忆→SNN→alaya→level）。
        self.brain.feed(
            stimulus_id,
            crate::soma::normalize_valence(next_valence),
            valence,
            action,
        );

        // 方向 5：观察探索后果（探索了才喂 explorer，学到「探索是否有害」）。
        if action == Action::Explore {
            self.explorer
                .observe(crate::soma::normalize_valence(next_valence).clamp(-1.0, 1.0));
        }

        (action, valence, orient)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ledger::FoodLedger;
    use crate::verifier::Verifier;

    /// 一条线杀线：跑 200 步，验证所有模块都被同一条 step 驱动、互不脱节。
    #[test]
    fn one_line_runs_all_modules() {
        // 外部签名收入（soma 不能自授信）。
        let verifier = Verifier::from_seed([42u8; 32]);
        let mut ledger = FoodLedger::new(verifier.verifying_key.clone());
        assert!(ledger.credit(verifier.sign_credit(1000.0, 0)));

        let mut p = Pipeline::new(50.0);
        let mut tap = ledger.tap();
        for _ in 0..200 {
            if p.coupling.soma.is_dead() {
                break;
            }
            let (_action, _valence, _orient) = p.step(7, &mut tap);
        }

        // 1. soma 存活（充足食物下不死）。
        assert!(!p.coupling.soma.is_dead(), "活体应存活");
        // 2. mind 记忆增长（每 tick 记经历）。
        assert!(p.coupling.mind.memory_len() > 0, "记忆应增长");
        // 3. associative 被驱动：刺激 7 有学习记录（soma 在设定点附近 → 后果≈0，V≈0 是正确结果，
        //    但「学过」这个机制必须被触发）。
        assert!(p.brain.associative.known(7), "associative 应学过刺激 7");
        // 4. 巩固条目存在（回忆→升级的载体）。
        assert!(p.brain.items.contains_key(&7), "应有刺激 7 的巩固条目");
        // 5. SNN 有脉冲（回忆=一次想起=一个脉冲）。
        assert!(p.brain.consolidator.recall_spikes > 0, "SNN 应有脉冲");
        // 6. 识别产出是合法动作倾向。
        let orient = p.brain.orient(7);
        assert!(matches!(orient, Orientation::Avoid | Orientation::Neutral | Orientation::Approach));
    }

    /// 闭环杀线：学到的危险 → orient Avoid → 本步动作被覆盖成保守 Rest（识别真的调制行为，不是算了不用）。
    #[test]
    fn learned_danger_overrides_action_to_conservative() {
        let verifier = Verifier::from_seed([7u8; 32]);
        let mut ledger = FoodLedger::new(verifier.verifying_key.clone());
        assert!(ledger.credit(verifier.sign_credit(1000.0, 0)));

        // 预训练：刺激 99 危险。
        let mut p = Pipeline::new(80.0); // 盈余
        for _ in 0..50 {
            p.brain.learn(99, -0.8);
        }
        let mut tap = ledger.tap();
        let (action, _valence, orient) = p.step(99, &mut tap);
        assert_eq!(orient, Orientation::Avoid, "危险刺激应产出 Avoid");
        assert_eq!(action, Action::Rest, "Avoid 应把动作覆盖成保守 Rest");
        assert_eq!(p.coupling.action_override, None, "override 应在 step 内被消费（用完即清）");
    }

    /// evolve 接线杀线：一条线可被评估（fitness=存活 tick）和繁殖（基因组变异→可遗传子代）。
    #[test]
    fn pipeline_is_evolvable() {
        let mut p = Pipeline::new(50.0);
        // 适应度 = 跑一条线 loop 的存活 tick。
        let f = p.fitness(500.0, 300);
        assert!(f > 0, "应存活若干 tick，实际 {f}");

        // 繁殖：基因组真随机变异 → 子代基因组与亲代不同（可遗传，evolve 接进一条线）。
        let child = p.reproduce(42, 0.5);
        let changed = child.genome.metabolism_decay_raw != p.genome.metabolism_decay_raw
            || child.genome.instinct_threshold_raw != p.genome.instinct_threshold_raw
            || child.genome.generative_order_raw != p.genome.generative_order_raw;
        assert!(changed, "子代基因组应变异（可遗传）");
    }

    /// 方向 2 杀线（跨身体状态共享）：同一 SharedBrain 被两个身体共享，
    /// 身体 A 学到的身份联想，身体 B 读得到（同一生命，不是两个独立脑）。
    #[test]
    fn shared_brain_cross_body_learning() {
        use std::sync::{Arc, Mutex};

        let brain = Arc::new(Mutex::new(SharedBrain::new()));
        // 身体 A（模拟 2D）：学到「刺激 3 = 危险」。
        {
            let mut b = brain.lock().unwrap();
            for _ in 0..50 {
                b.feed(3, -0.8, 0.0, Action::Explore);
            }
        }
        // 身体 B（模拟 Minecraft）：读到身体 A 学到的（同一脑，共享潜伏状态）。
        let orient = brain.lock().unwrap().orient(3);
        assert_eq!(orient, Orientation::Avoid, "身体 B 应读到身体 A 学到的危险");
        // 隔离：身体 B 自己没喂过刺激 3，但共享脑里已有 A 的学习。
        assert!(brain.lock().unwrap().associative.known(3), "共享脑应有刺激 3 的学习记录");
    }

    /// pipeline 串起 共享脑 + 探索 + 泛化（诚实口径：step 实际驱动的三条线；
    /// 多驱动仲裁/Baldwin/协同演化是独立入口，见 codex 审计降级）。
    #[test]
    fn pipeline_wires_brain_explorer_generalization() {
        use crate::drives::{arbitrate, needs_to_drives};
        use crate::evolve::{fitness_with_learning, HeritableOrganism};

        let verifier = Verifier::from_seed([1u8; 32]);
        let mut ledger = FoodLedger::new(verifier.verifying_key.clone());
        assert!(ledger.credit(verifier.sign_credit(1000.0, 0)));

        let mut p = Pipeline::new(50.0);
        let mut tap = ledger.tap();
        for _ in 0..100 {
            if p.coupling.soma.is_dead() {
                break;
            }
            let (_a, _v, _o) = p.step(7, &mut tap);
        }

        // 方向 1 + 2：共享脑被喂（outcome → associative + consolidation）。
        assert!(p.brain.associative.known(7), "共享脑应有刺激 7 学习记录");
        assert!(p.brain.consolidator.recall_spikes > 0, "巩固 SNN 应有脉冲");

        // 方向 3：多驱动仲裁（同一条线可调用，选最紧急驱动）。
        let drives = needs_to_drives(p.coupling.soma.energy(), 0.5, 0.0, 0.0);
        assert!(arbitrate(&drives).is_some(), "多驱动仲裁应选出最紧急驱动");

        // 方向 5：自适应探索器在 pipeline 里（step 已驱动它）。
        let _ = p.explorer.should_explore();

        // 方向 6：泛化预测（brain 的 associative 有 predict_generalized，step 用它）。
        let sim = |x: u32, y: u32| 1.0 / (1.0 + (x as i64 - y as i64).abs() as f64);
        let _orient_gen = p.brain.orient_generalized(8, sim);

        // 方向 4：Baldwin fitness（alaya 进决策，学习塑造存活）。
        let org = HeritableOrganism::new(p.genome, p.coupling.mind.clone());
        let f = fitness_with_learning(&org, 500.0, 100);
        assert!(f > 0, "Baldwin fitness 应存活");
    }

    /// 门控仲裁冲突杀线（codex 缺口4）：危险(Avoid) + 想探索(should_explore) → Avoid 赢（Rest）。
    #[test]
    fn danger_gate_overrides_explore_gate() {
        let mut p = Pipeline::new(80.0);
        for _ in 0..50 {
            p.brain.learn(99, -0.8); // 学到刺激 99 危险
        }
        assert!(p.explorer.should_explore(), "explorer 初始应想探索");
        assert_eq!(p.gate(Orientation::Avoid), Some(Action::Rest), "危险应压过探索门控");
        assert_eq!(p.gate(Orientation::Neutral), None, "无危险+想探索应交给 FEP");
    }
}
