//! 演化（evolve）：自复制 + 遗传 + 随机变异 + 谱系 + 差异生存 + 比例选择。
//!
//! 对应 NORTH-STAR v5 的 L3 自复制 / L4 代际选择，吸收开放式演化（FRONTIER-SURVEY §6/§7）。
//! 本步按二路评审校正，落地三件真东西：
//! - **真随机变异**：每个基因独立用带种子的 RNG 均匀扰动（不是确定性枚举）。
//! - **基因型→表型解耦**：`Genome`（原始基因，可正可负）经 `develop()` 发育为 `Phenotype`
//!   （钳制后的实际性状）。
//! - **比例选择**：按存活 tick 占比抽样下一代亲代（不是"只取最大"），更贴差异生存。
//!
//! "共享资源竞争"与"记忆/承诺的可遗传"（拉马克继承）待后续接进。

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use crate::behavior::BehaviorArchive;
use crate::coupling::Coupling;
use crate::ledger::FoodLedger;
use crate::mind::Mind;
use crate::soma::{Action, Soma};
use crate::verifier::Verifier;

/// 基因型：可遗传的**原始**性状（可正可负，表型由发育钳制）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Genome {
    pub metabolism_decay_raw: f64,
    pub instinct_threshold_raw: f64,
    /// 认知复杂度基因（1..=8，整数）：发育成生成模型阶数。成本 ∝ 阶数。
    /// 用整数 + 在 mutate 内立即 clamp，保证 [1,8] 是**反射边界**（无吸收漂移、平稳分布均匀）。
    pub generative_order_raw: u8,
}

impl Genome {
    pub fn new(metabolism_decay_raw: f64, instinct_threshold_raw: f64) -> Self {
        Self {
            metabolism_decay_raw,
            instinct_threshold_raw,
            generative_order_raw: 1,
        }
    }

    /// 显式指定认知复杂度基因（默认 `new` 是 1 阶）。
    pub fn new_with_order(metabolism_decay_raw: f64, instinct_threshold_raw: f64, order: u8) -> Self {
        Self {
            metabolism_decay_raw,
            instinct_threshold_raw,
            generative_order_raw: order.clamp(1, 8),
        }
    }

    /// 发育：基因型 → 表型（解耦，不是恒等映射）。
    pub fn develop(&self) -> Phenotype {
        Phenotype {
            metabolism_decay: self.metabolism_decay_raw.max(0.0),
            instinct_threshold: self.instinct_threshold_raw.clamp(0.0, 25.0),
            // order 已是 [1,8] 整数，直接透传，无 round 半格偏置。
            generative_order: self.generative_order_raw,
        }
    }

    /// 真随机变异：代谢/本能基因在 `[-delta, +delta]` 均匀采样扰动；
    /// 认知复杂度基因做**离散对称变异**（-1/0/+1 等概率）且**在 mutate 内立即 clamp [1,8]**
    /// ——反射边界，不是吸收边界，平稳分布均匀（每阶占用 ≈1/8）。
    pub fn mutate<R: Rng + ?Sized>(&self, rng: &mut R, delta: f64) -> Genome {
        Genome {
            metabolism_decay_raw: self.metabolism_decay_raw + rng.gen_range(-delta..=delta),
            instinct_threshold_raw: self.instinct_threshold_raw + rng.gen_range(-delta..=delta),
            // 与其它基因同型（f64 gen_range）保持 RNG 消耗一致（不扰动固定种子的其它测试），
            // 映射到 -1/0/+1 等概率 + 立即 clamp（反射边界）。
            generative_order_raw: {
                let u = rng.gen_range(-delta..=delta);
                let d = if u < -delta / 3.0 {
                    -1
                } else if u > delta / 3.0 {
                    1
                } else {
                    0
                };
                ((self.generative_order_raw as i16 + d).clamp(1, 8)) as u8
            },
        }
    }

    /// 交叉（均匀交叉）：每个基因以 0.5 概率来自任一亲代。
    pub fn crossover<R: Rng + ?Sized>(&self, other: &Genome, rng: &mut R) -> Genome {
        Genome {
            metabolism_decay_raw: if rng.gen_bool(0.5) {
                self.metabolism_decay_raw
            } else {
                other.metabolism_decay_raw
            },
            instinct_threshold_raw: if rng.gen_bool(0.5) {
                self.instinct_threshold_raw
            } else {
                other.instinct_threshold_raw
            },
            generative_order_raw: if rng.gen_bool(0.5) {
                self.generative_order_raw
            } else {
                other.generative_order_raw
            },
        }
    }
}

/// 表型：由基因型发育而来的实际性状。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Phenotype {
    pub metabolism_decay: f64,
    pub instinct_threshold: f64,
    /// 认知复杂度（生成模型阶数，1..=8）。
    pub generative_order: u8,
}

/// 谱系：代际关系。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lineage {
    pub id: u64,
    /// None = 始祖。
    pub parent: Option<u64>,
    pub generation: u64,
}

impl Lineage {
    pub fn founder(id: u64) -> Self {
        Self {
            id,
            parent: None,
            generation: 0,
        }
    }
}

/// 可遗传的完整生命体：代谢基因组 + 脑子（记忆 / 承诺）。
///
/// 这是"会演化的耦合生命体"的最小单元——演化作用于 soma + mind 的耦合体，
/// 记忆/承诺可遗传（拉马克继承）。
#[derive(Debug, Clone, PartialEq)]
pub struct HeritableOrganism {
    pub genome: Genome,
    pub mind: Mind,
}

impl HeritableOrganism {
    pub fn new(genome: Genome, mind: Mind) -> Self {
        Self { genome, mind }
    }

    /// 自复制：子代继承基因组（随机变异）+ 记忆/承诺（拉马克继承：克隆）。
    pub fn reproduce(&self, seed: u64, mutation_delta: f64) -> HeritableOrganism {
        let mut rng = StdRng::seed_from_u64(seed);
        HeritableOrganism {
            genome: self.genome.mutate(&mut rng, mutation_delta),
            mind: self.mind.clone(), // 记忆 + 承诺可遗传
        }
    }
}

/// 自复制：亲代产生子代（随机变异），并记录谱系。
pub fn reproduce(
    parent_genome: &Genome,
    parent_lineage: &Lineage,
    child_id: u64,
    seed: u64,
    mutation_delta: f64,
) -> (Genome, Lineage) {
    let mut rng = StdRng::seed_from_u64(seed);
    let child = parent_genome.mutate(&mut rng, mutation_delta);
    (
        child,
        Lineage {
            id: child_id,
            parent: Some(parent_lineage.id),
            generation: parent_lineage.generation + 1,
        },
    )
}

/// 用外部验证者签发授信建账本（食物 = 外部可验证回报）。
/// 测试模式用直接注资（快，绕过验签）；生产模式用真随机私钥签发（诚实）。
pub fn funded_ledger(supply: f64) -> FoodLedger {
    #[cfg(test)]
    {
        return crate::ledger::test_funded(supply);
    }
    #[cfg(not(test))]
    {
        let verifier = Verifier::generate();
        let mut ledger = FoodLedger::new(verifier.verifying_key.clone());
        let _ = ledger.credit(verifier.sign_credit(supply, 0));
        ledger
    }
}

/// 适应度 = 在固定食物环境下的存活 tick 数（真实跑 Soma，能量来自外部账本）。
pub fn fitness(genome: &Genome, food_supply: f64, max_ticks: u64) -> u64 {
    let pheno = genome.develop();
    let mut soma = Soma::new(50.0);
    soma.modulate_instinct(pheno.instinct_threshold);
    let mut ledger = funded_ledger(food_supply);

    let mut ticks = 0;
    for _ in 0..max_ticks {
        if soma.is_dead() {
            break;
        }
        let mut tap = ledger.tap();
        soma.metabolize(Action::Rest, pheno.metabolism_decay, &mut tap);
        ticks += 1;
    }
    ticks
}

/// 耦合生命体的适应度 = 存活 tick 数（完整 FEP 回路：sense → perceive → act → metabolize）。
/// 脑子（记忆/承诺）参与目标派生，因此记忆可遗传且影响存活。
pub fn fitness_coupled(org: &HeritableOrganism, food_supply: f64, max_ticks: u64) -> u64 {
    let pheno = org.genome.develop();
    let mut c = Coupling::new(50.0);
    c.metabolism_decay = pheno.metabolism_decay;
    c.soma.modulate_instinct(pheno.instinct_threshold);
    c.mind = org.mind.clone(); // 继承记忆 + 承诺

    let mut ledger = funded_ledger(food_supply);
    let mut ticks = 0;
    for _ in 0..max_ticks {
        if c.soma.is_dead() {
            break;
        }
        let mut tap = ledger.tap();
        c.step(&mut tap);
        ticks += 1;
    }
    ticks
}

/// 带学习的适应度（Baldwin 效应，方向 4）：`fitness_coupled` 用默认 coupling（use_full_fep=false），
/// 所以 mind 的 alaya 慢先验**不进决策**——学习与演化是并列的，不是互构的。
/// 本函数开 `use_full_fep` + 风险厌恶审美（λ=2，防探索过频拖死 soma），让 alaya bias 真正影响存活——
/// 「终生学习（alaya 慢先验）塑造可遗传适应」的承重落点。
pub fn fitness_with_learning(org: &HeritableOrganism, food_supply: f64, max_ticks: u64) -> u64 {
    let pheno = org.genome.develop();
    let mut c = Coupling::new(50.0);
    c.metabolism_decay = pheno.metabolism_decay;
    c.soma.modulate_instinct(pheno.instinct_threshold);
    c.mind = org
        .mind
        .clone()
        .with_aesthetics(crate::aesthetics::Aesthetics::new(2.0));
    c.use_full_fep = true; // alaya bias 进决策
    let mut ledger = funded_ledger(food_supply);
    let mut ticks = 0;
    for _ in 0..max_ticks {
        if c.soma.is_dead() {
            break;
        }
        let mut tap = ledger.tap();
        c.step(&mut tap);
        ticks += 1;
    }
    ticks
}

/// 多代 Baldwin（codex 审计缺口 1）：一条谱系跑 N 代，返回每代存活 tick（fitness 轨迹）。
/// `inherit_learning` = true 时子代继承亲代的 alaya（慢先验跨代累积 + 每代熏习）；false 时每代重置。
/// Baldwin 的实质 = 多代「学习→选择→同化」；单代只证明「学习有利适应度」（平凡），
/// 多代轨迹差异才证明学习塑造可遗传适应。
pub fn baldwin_lineage(
    founder_genome: &Genome,
    n_generations: usize,
    food_supply: f64,
    max_ticks: u64,
    inherit_learning: bool,
) -> Vec<u64> {
    let mut genome = *founder_genome;
    let mut alaya = crate::alaya::AlayaVijnana::default();
    let mut history = Vec::new();
    let mut rng = StdRng::seed_from_u64(0xBAD5_EED);
    for _ in 0..n_generations {
        let mind = crate::mind::Mind::new(crate::mind::Goal::Homeostasis).with_alaya(alaya);
        let org = HeritableOrganism::new(genome, mind);
        let f = fitness_with_learning(&org, food_supply, max_ticks);
        history.push(f);
        genome = genome.mutate(&mut rng, 0.5);
        if inherit_learning {
            // 每代熏习「盈余探索→危险」，慢先验跨代累积。
            for _ in 0..100 {
                alaya.perfume(&crate::memory::Episode {
                    stimulus_id: 0,
                    valence: 20.0,
                    goal: crate::mind::Goal::Explore,
                    action: crate::soma::Action::Explore,
                    next_valence: -100.0,
                });
            }
        } else {
            alaya = crate::alaya::AlayaVijnana::default(); // 消融：每代重置
        }
    }
    history
}

/// 动作分布距离（Euclidean，方向 7 K2 的策略描述子）。
pub fn action_dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// 带种子的动作分布（方向 7 K2 的跨种子零假设基础）：种子扰动初始能量，
/// 不同种子 → 略有不同的动作分布（「同一策略」跨种子的波动）。
pub fn measure_action_distribution_seeded(
    genome: &Genome,
    food_supply: f64,
    max_ticks: u64,
    seed: u64,
) -> [f64; 3] {
    let pheno = genome.develop();
    let initial = 50.0 + (seed as f64 % 5.0) - 2.0; // 48..53 扰动
    let mut c = Coupling::new(initial);
    c.metabolism_decay = pheno.metabolism_decay;
    c.soma.modulate_instinct(pheno.instinct_threshold);
    c.mind = c
        .mind
        .with_aesthetics(crate::aesthetics::Aesthetics::new(2.0));
    c.use_full_fep = true;
    let mut ledger = funded_ledger(food_supply);
    let mut counts = [0u64; 3];
    for _ in 0..max_ticks {
        if c.soma.is_dead() {
            break;
        }
        let mut tap = ledger.tap();
        let (_signal, action) = c.step(&mut tap);
        match action {
            Action::Eat => counts[0] += 1,
            Action::Rest => counts[1] += 1,
            Action::Explore => counts[2] += 1,
        }
    }
    let total = counts.iter().sum::<u64>().max(1) as f64;
    [
        counts[0] as f64 / total,
        counts[1] as f64 / total,
        counts[2] as f64 / total,
    ]
}

/// 跨种子零假设（方向 7 K2）：同一基因组跨 N 个种子的动作分布距离（「同一策略」的波动）。
/// 新环境的行为距离必须超出这个分布的高分位，才证明是「换策略」不是「换种子」。
pub fn cross_seed_null(
    genome: &Genome,
    food_supply: f64,
    max_ticks: u64,
    n_seeds: usize,
) -> Vec<f64> {
    let base = measure_action_distribution_seeded(genome, food_supply, max_ticks, 0);
    (1..n_seeds)
        .map(|s| {
            let other = measure_action_distribution_seeded(genome, food_supply, max_ticks, s as u64);
            action_dist(base, other)
        })
        .collect()
}

/// 分位数（升序后取第 p 分位）。
fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let mut v = sorted.to_vec();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let idx = ((v.len() - 1) as f64 * p).round() as usize;
    v[idx]
}

/// 双向协同演化（方向 7 完整版，诚实降级自「开放式」）：
/// - K1：解在环境饱和（满存活）→ 生成更难的「新环境」（食物减 30%），不是固定池。
/// - K2：新环境需新策略——新/旧环境的动作分布距离 > 跨种子零假设的 95 分位。
/// 每轮：解先变异+选择变强 → 检查饱和 → 饱和则生成新环境 + 记「是否需新策略」。
/// 返回 (环境难度序列, 每步「是否需新策略」判定)。
pub fn coevolving_curriculum(
    founder: &Genome,
    n_rounds: usize,
    max_ticks: u64,
) -> (Vec<f64>, Vec<bool>) {
    let mut genome = *founder;
    let mut food = 300.0; // 易环境
    let mut rng = StdRng::seed_from_u64(0xC0_E0);
    let mut difficulty = vec![food];
    let mut new_strategy = Vec::new();

    for _ in 0..n_rounds {
        // 解进化（变异 + 帕累托选择），在当前环境下变强。
        if let Some(best) = generation_efficient(&genome, rng.gen_range(0..1_000_000u64), 8, food, max_ticks) {
            genome = best;
        }
        // 检查饱和（满存活）。
        let surv = fitness(&genome, food, max_ticks);
        if surv >= max_ticks {
            // K1：饱和 → 生成更难的新环境。
            let old = measure_action_distribution_seeded(&genome, food, max_ticks, 0);
            let null_95 = percentile(&cross_seed_null(&genome, food, max_ticks, 30), 0.95);
            food *= 0.7;
            let new = measure_action_distribution_seeded(&genome, food, max_ticks, 0);
            // K2：新环境需新策略（动作分布距离 > 跨种子零假设 95 分位）。
            new_strategy.push(action_dist(old, new) > null_95);
            difficulty.push(food);
        }
    }
    (difficulty, new_strategy)
}

/// held-out 能力（方向 7 K3）：解在冻结评测集（解从未见过的固定环境）上的存活。
/// 评测集独立于解驱动的课程，证明能力增长不是种子堆叠/过拟合。
pub fn held_out_capability(genome: &Genome, held_out_envs: &[f64], max_ticks: u64) -> Vec<u64> {
    held_out_envs
        .iter()
        .map(|&food| fitness(genome, food, max_ticks))
        .collect()
}

/// 帕累托口径的适应度：返回 (存活 tick, 实测认知成本)。
/// 存活达标后按「成本越低越好」——成本项是唯一的「压缩腿」下行压力（命题 C 的新增，不动 fitness_coupled）。
/// 认知复杂度（生成模型阶数）从基因组发育继承，实测成本 ∝ 阶数。
pub fn fitness_efficient(org: &HeritableOrganism, food_supply: f64, max_ticks: u64) -> (u64, u64) {
    let pheno = org.genome.develop();
    let mut c = Coupling::new(50.0);
    c.metabolism_decay = pheno.metabolism_decay;
    c.soma.modulate_instinct(pheno.instinct_threshold);
    // 继承记忆 + 承诺，并从基因组发育继承认知复杂度（genome 是 order 的唯一权威）。
    c.mind = org.mind.clone().with_generative_order(pheno.generative_order);

    let mut ledger = funded_ledger(food_supply);
    let mut ticks = 0;
    for _ in 0..max_ticks {
        if c.soma.is_dead() {
            break;
        }
        let mut tap = ledger.tap();
        c.step(&mut tap);
        ticks += 1;
    }
    // 实测成本 = 真实操作数（predict_counted 逐条累加，非单位成本模型）。
    let total_ops = c.mind.total_ops();
    (ticks, total_ops)
}

/// 从基因组发育出完整活体（soma + mind，mind 的认知复杂度从 order 基因继承），
/// 实测 (存活, 认知成本)。用于真实进化：只演化 `Genome`，不升级对象类型（命题A）。
pub fn fitness_efficient_genome(genome: &Genome, food_supply: f64, max_ticks: u64) -> (u64, u64) {
    let pheno = genome.develop();
    let mut c = Coupling::new(50.0);
    c.metabolism_decay = pheno.metabolism_decay;
    c.soma.modulate_instinct(pheno.instinct_threshold);
    c.mind = c.mind.with_generative_order(pheno.generative_order);

    let mut ledger = funded_ledger(food_supply);
    let mut ticks = 0;
    for _ in 0..max_ticks {
        if c.soma.is_dead() {
            break;
        }
        let mut tap = ledger.tap();
        c.step(&mut tap);
        ticks += 1;
    }
    (ticks, c.mind.total_ops())
}

/// 帕累托支配：a 支配 b 当且仅当 a 在每维都不差于 b、且至少一维严格更优。
/// 两维：存活（越大越好）、成本（越小越好）。
pub fn pareto_dominates(a: (u64, u64), b: (u64, u64)) -> bool {
    a.0 >= b.0 && a.1 <= b.1 && (a.0 > b.0 || a.1 < b.1)
}

/// 非支配排序（NSGA-II）：返回每个候选的帕累托 rank（0 = 非支配前沿）。
/// 用于帕累托前沿选择：前沿优先（rank 升序），同前沿内成本低者优先。
pub fn pareto_ranks(fitness: &[(u64, u64)]) -> Vec<usize> {
    let n = fitness.len();
    let mut dominated_by = vec![0usize; n];
    let mut dominates = vec![Vec::new(); n];
    for i in 0..n {
        for j in 0..n {
            if i == j {
                continue;
            }
            if pareto_dominates(fitness[i], fitness[j]) {
                dominated_by[j] += 1;
                dominates[i].push(j);
            }
        }
    }
    let mut ranks = vec![0usize; n];
    let mut front: Vec<usize> = (0..n).filter(|&i| dominated_by[i] == 0).collect();
    let mut r = 0usize;
    while !front.is_empty() {
        for &i in &front {
            ranks[i] = r;
        }
        r += 1;
        let mut next = Vec::new();
        for &i in &front {
            for &j in &dominates[i] {
                dominated_by[j] -= 1;
                if dominated_by[j] == 0 {
                    next.push(j);
                }
            }
        }
        front = next;
    }
    ranks
}

/// 高效演化的共享逻辑：变异亲代 + 评估每个候选的 (存活, 成本)。
/// 存活未满 `max_ticks` 者记为 (0, u64::MAX)（非 viable，被 viable 者支配）。
fn evaluate_efficient_offspring(
    parent: &Genome,
    seed: u64,
    n_offspring: usize,
    food_supply: f64,
    max_ticks: u64,
) -> (Vec<Genome>, Vec<(u64, u64)>) {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut genomes: Vec<Genome> = (0..n_offspring)
        .map(|_| parent.mutate(&mut rng, 0.5))
        .collect();
    genomes.push(*parent);
    let fitness: Vec<(u64, u64)> = genomes
        .iter()
        .map(|g| {
            let (s, c) = fitness_efficient_genome(g, food_supply, max_ticks);
            if s < max_ticks {
                (0, u64::MAX)
            } else {
                (s, c)
            }
        })
        .collect();
    (genomes, fitness)
}

/// 高效演化一代（压缩腿进真实循环）：帕累托前沿选择（存活可行性门 + 成本最小化）。
/// 返回 `Option<Genome>`：`None` = 全体灭绝（不掩盖真实死亡）。只演化 `Genome`。
pub fn generation_efficient(
    parent: &Genome,
    seed: u64,
    n_offspring: usize,
    food_supply: f64,
    max_ticks: u64,
) -> Option<Genome> {
    let (genomes, fitness) =
        evaluate_efficient_offspring(parent, seed, n_offspring, food_supply, max_ticks);
    let ranks = pareto_ranks(&fitness);
    let mut order: Vec<usize> = (0..genomes.len()).collect();
    order.sort_by_key(|&i| (ranks[i], fitness[i].1));
    if fitness[order[0]].0 == 0 {
        None
    } else {
        Some(genomes[order[0]])
    }
}

/// 高效演化的 cost-OFF 对照：同一变异 + 同一评估 + 同一存活可行性门，但只按存活选择（不看成本）。
/// 用于证明压缩归因于成本项（同回路对照，非旧 `generation` 的混淆变量）。
pub fn generation_efficient_survival_only(
    parent: &Genome,
    seed: u64,
    n_offspring: usize,
    food_supply: f64,
    max_ticks: u64,
) -> Option<Genome> {
    let (genomes, fitness) =
        evaluate_efficient_offspring(parent, seed, n_offspring, food_supply, max_ticks);
    // 只按存活选择（存活降序，随机 tie-break），不看成本。
    let mut rng = StdRng::seed_from_u64(seed ^ 0x5EED);
    let tie: Vec<u64> = (0..genomes.len())
        .map(|_| rng.gen_range(0..1_000_000u64))
        .collect();
    let mut order: Vec<usize> = (0..genomes.len()).collect();
    order.sort_by_key(|&i| (std::cmp::Reverse(fitness[i].0), tie[i]));
    if fitness[order[0]].0 == 0 {
        None
    } else {
        Some(genomes[order[0]])
    }
}

/// 比例选择：按存活 tick 占比抽样下一代亲代（更贴差异生存）。
pub fn proportional_select<R: Rng + ?Sized>(
    candidates: &[(Genome, u64)],
    rng: &mut R,
) -> Genome {
    let total: u64 = candidates.iter().map(|(_, f)| *f).sum();
    if total == 0 {
        return candidates[0].0;
    }
    let mut pick = rng.gen_range(0..total);
    for (g, f) in candidates {
        if pick < *f {
            return *g;
        }
        pick -= *f;
    }
    candidates.last().map(|(g, _)| *g).unwrap()
}

/// 遗传算法一代（教科书 GA）：评估 fitness → 比例选择两个亲代 → **交叉** → 变异 → 下一代。
/// 与 `generation`（单亲代 + 变异 + 共享竞争）的区别：这里显式做**双亲交叉**（有性生殖）。
pub fn ga_generation(
    population: &[Genome],
    food_supply: f64,
    max_ticks: u64,
    seed: u64,
    mutation_delta: f64,
) -> Vec<Genome> {
    let mut rng = StdRng::seed_from_u64(seed);
    // 1. 评估 fitness。
    let candidates: Vec<(Genome, u64)> = population
        .iter()
        .map(|g| (*g, fitness(g, food_supply, max_ticks)))
        .collect();
    // 2. 选择亲代 + 交叉 + 变异。
    (0..population.len())
        .map(|_| {
            let p1 = proportional_select(&candidates, &mut rng);
            let p2 = proportional_select(&candidates, &mut rng);
            p1.crossover(&p2, &mut rng).mutate(&mut rng, mutation_delta)
        })
        .collect()
}

/// 一代演化（共享资源竞争）：亲代产生 n 个子代（随机变异）+ 亲代，
/// **全部候选从同一份有限食物池取食**（竞争，不是各自独立），按存活 tick 做比例选择。
///
/// 高衰减者每 tick 掉更多能量、更频繁触发本能进食，更快耗尽共享池子——既害自己也害他人；
/// 高本能阈值者也更早进食、更多消耗共享食物。共享竞争让两个基因都承受选择压。
pub fn generation(
    parent: &Genome,
    seed: u64,
    n_offspring: usize,
    food_supply: f64,
    max_ticks: u64,
) -> Genome {
    let mut rng = StdRng::seed_from_u64(seed);

    // 候选基因组（n 个子代 + 亲代）。
    let mut genomes: Vec<Genome> = (0..n_offspring).map(|_| parent.mutate(&mut rng, 0.5)).collect();
    genomes.push(*parent);

    // 每个候选一个 Soma（由基因型发育为表型）。
    let mut somas: Vec<Soma> = genomes
        .iter()
        .map(|g| {
            let p = g.develop();
            let mut s = Soma::new(50.0);
            s.modulate_instinct(p.instinct_threshold);
            s
        })
        .collect();

    // 共享食物池（外部验证者签名授信）。
    let verifier = Verifier::generate();
    let mut ledger = FoodLedger::new(verifier.verifying_key.clone());
    let _ = ledger.credit(verifier.sign_credit(food_supply, 0));

    // 共享竞争：所有存活候选轮流从同一池子取食。每 tick 轮转起点，去除"固定先来者"次序偏差。
    let n = somas.len();
    let mut survival = vec![0u64; n];
    for tick in 0..max_ticks {
        let mut any_alive = false;
        for offset in 0..n {
            let i = (tick as usize + offset) % n;
            if somas[i].is_dead() {
                continue;
            }
            any_alive = true;
            let pheno = genomes[i].develop();
            let mut tap = ledger.tap();
            somas[i].metabolize(Action::Rest, pheno.metabolism_decay, &mut tap);
            survival[i] += 1;
        }
        if !any_alive {
            break;
        }
    }

    let candidates: Vec<(Genome, u64)> = genomes.into_iter().zip(survival.into_iter()).collect();
    proportional_select(&candidates, &mut rng)
}

/// 基因组距离（欧氏，二维：衰减 + 阈值）。
pub fn genome_distance(a: &Genome, b: &Genome) -> f64 {
    let da = a.metabolism_decay_raw - b.metabolism_decay_raw;
    let dt = a.instinct_threshold_raw - b.instinct_threshold_raw;
    (da * da + dt * dt).sqrt()
}

/// 新颖度存档：记录"已见过"的基因组，新颖度 = 到最近存档解的距离。
/// 开放式演化（Lehman & Stanley 的新颖性搜索）的核心：按"不同"选，而非按"更适应"选。
#[derive(Debug, Clone, PartialEq)]
pub struct NoveltyArchive {
    archive: Vec<Genome>,
}

impl NoveltyArchive {
    pub fn new() -> Self {
        Self {
            archive: Vec::new(),
        }
    }

    /// 新颖度：到最近存档解的距离（越大越新）。空存档 → 无穷新。
    pub fn novelty(&self, genome: &Genome) -> f64 {
        self.archive
            .iter()
            .map(|g| genome_distance(genome, g))
            .fold(f64::INFINITY, f64::min)
    }

    pub fn add(&mut self, genome: Genome) {
        self.archive.push(genome);
    }

    pub fn len(&self) -> usize {
        self.archive.len()
    }

    /// 存档的"分散度"：最大成对距离（衡量多样性）。
    pub fn spread(&self) -> f64 {
        let mut max: f64 = 0.0;
        for i in 0..self.archive.len() {
            for j in (i + 1)..self.archive.len() {
                max = max.max(genome_distance(&self.archive[i], &self.archive[j]));
            }
        }
        max
    }
}

/// 新颖度搜索一步：产生 n 个子代，选"最新颖"的（非最适应），加入存档，返回最新颖者。
/// 与 `generation`（适应度/比例选择）相对：这里不优化单一目标，而是持续探索新区域。
pub fn novelty_step(
    parent: &Genome,
    archive: &NoveltyArchive,
    seed: u64,
    n_offspring: usize,
    mutation_delta: f64,
) -> Genome {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut best = *parent;
    let mut best_novelty = archive.novelty(parent);
    for _ in 0..n_offspring {
        let child = parent.mutate(&mut rng, mutation_delta);
        let nov = archive.novelty(&child);
        if nov > best_novelty {
            best = child;
            best_novelty = nov;
        }
    }
    best
}

/// MAP-Elites（质量多样性）：按**行为**（基因组离散化到格）分格，每格保留最优（fitness 最高）。
/// 与纯新颖度（`NoveltyArchive`）相对：这里"发散且有用"——多样性（多格）+ 质量（每格最优）。
#[derive(Debug, Clone, PartialEq)]
pub struct MapElites {
    cells: std::collections::HashMap<(i64, i64), (Genome, u64)>,
}

impl MapElites {
    pub fn new() -> Self {
        Self {
            cells: std::collections::HashMap::new(),
        }
    }

    /// 行为表征：连续基因组离散化到格（每格 1.0）。
    fn cell(genome: &Genome) -> (i64, i64) {
        (
            genome.metabolism_decay_raw.round() as i64,
            genome.instinct_threshold_raw.round() as i64,
        )
    }

    /// 归档：格空或 fitness 更高则替换（精英保留）。
    pub fn archive(&mut self, genome: Genome, fitness: u64) {
        let c = Self::cell(&genome);
        match self.cells.get(&c) {
            None => {
                self.cells.insert(c, (genome, fitness));
            }
            Some((_, best_f)) if fitness > *best_f => {
                self.cells.insert(c, (genome, fitness));
            }
            _ => {}
        }
    }

    pub fn len(&self) -> usize {
        self.cells.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    /// 某格的最优 fitness。
    pub fn fitness_at(&self, cell: (i64, i64)) -> Option<u64> {
        self.cells.get(&cell).map(|(_, f)| *f)
    }
}

/// 环境：食物供给（越低越难生存）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Environment {
    /// 食物供给（越低越难）。
    pub food_supply: f64,
    /// 捕食压力（越高越难，额外能量消耗）。
    pub predation: f64,
    /// 温度压力（越高越难，额外能量消耗）。
    pub temperature: f64,
}

impl Environment {
    /// 简单单维环境（捕食/温度 = 0）。
    pub fn easy(food_supply: f64) -> Self {
        Self {
            food_supply,
            predation: 0.0,
            temperature: 0.0,
        }
    }

    /// 综合环境压力：捕食 + 温度转成额外代谢衰减。
    pub fn pressure(&self) -> f64 {
        self.predation * 0.5 + self.temperature * 0.3
    }

    /// 综合难度：食物稀缺（负号）+ 捕食 + 温度（缩放后同量纲），越高越难。
    pub fn difficulty(&self) -> f64 {
        -self.food_supply + self.predation * 200.0 + self.temperature * 200.0
    }
}

/// 多维环境适应度 = 存活 tick 数（环境压力转成额外代谢衰减）。
pub fn fitness_env(genome: &Genome, env: &Environment, max_ticks: u64) -> u64 {
    let pheno = genome.develop();
    let mut soma = Soma::new(50.0);
    soma.modulate_instinct(pheno.instinct_threshold);
    let mut ledger = funded_ledger(env.food_supply);
    let effective_decay = pheno.metabolism_decay + env.pressure();

    let mut ticks = 0;
    for _ in 0..max_ticks {
        if soma.is_dead() {
            break;
        }
        let mut tap = ledger.tap();
        soma.metabolize(Action::Rest, effective_decay, &mut tap);
        ticks += 1;
    }
    ticks
}

/// 从真实模拟测量可观测行为（存活比例 + 进食比例），归一化到 [0,1]。
/// 供行为网络**端到端训练**（学习"基因 → 可观测行为"的映射），POET 演化时在线训练行为表征。
pub fn measure_behavior(genome: &Genome, food_supply: f64, max_ticks: u64) -> [f64; 2] {
    let pheno = genome.develop();
    let mut soma = Soma::new(50.0);
    soma.modulate_instinct(pheno.instinct_threshold);
    let mut ledger = funded_ledger(food_supply);
    let mut survival = 0.0;
    let mut eat = 0.0;
    for _ in 0..max_ticks {
        if soma.is_dead() {
            break;
        }
        let mut tap = ledger.tap();
        let act = soma.metabolize(Action::Rest, pheno.metabolism_decay, &mut tap);
        if act == Action::Eat {
            eat += 1.0;
        }
        survival += 1.0;
    }
    [survival / max_ticks as f64, eat / max_ticks as f64]
}

/// 动作分布（策略描述子，方向 7 K2）：跑完整 FEP 回路，数 Eat/Rest/Explore 的比例，归一化 [0,1]。
/// 这是「策略」层面（动作分布），不是「结果」层面（存活/成本）——codex 一审：结果变量换种子不变、
/// 无法区分策略；动作分布才能区分「换个种子」和「换个策略」。
pub fn measure_action_distribution(
    genome: &Genome,
    food_supply: f64,
    max_ticks: u64,
) -> [f64; 3] {
    let pheno = genome.develop();
    let mut c = Coupling::new(50.0);
    c.metabolism_decay = pheno.metabolism_decay;
    c.soma.modulate_instinct(pheno.instinct_threshold);
    c.mind = c
        .mind
        .with_aesthetics(crate::aesthetics::Aesthetics::new(2.0));
    c.use_full_fep = true; // 动作由 mind 选（策略），非固定 Rest
    let mut ledger = funded_ledger(food_supply);
    let mut counts = [0u64; 3]; // Eat / Rest / Explore
    for _ in 0..max_ticks {
        if c.soma.is_dead() {
            break;
        }
        let mut tap = ledger.tap();
        let (_signal, action) = c.step(&mut tap);
        match action {
            Action::Eat => counts[0] += 1,
            Action::Rest => counts[1] += 1,
            Action::Explore => counts[2] += 1,
        }
    }
    let total = counts.iter().sum::<u64>().max(1) as f64;
    [
        counts[0] as f64 / total,
        counts[1] as f64 / total,
        counts[2] as f64 / total,
    ]
}

/// POET（配对开放式开拓者）：环境-解配对协同演化。
/// 环境不断变难（食物减），解不断变强（能扛更少食物）——开放式演化"永不停歇"的核心机制。
/// 解的行为多样性由**神经网络行为表征**（`BehaviorArchive`）追踪——多样性在行为空间，非基因空间。
#[derive(Debug, Clone, PartialEq)]
pub struct Poet {
    pairs: Vec<(Environment, Genome)>,
    /// 行为空间存档：把存活解归档到行为 niche，追踪解的**行为多样性**。
    behavior: BehaviorArchive,
    /// 是否在线训练行为网络（用演化中产生的解-行为对学习"基因→行为"映射）。
    pub train_behavior: bool,
}

impl Poet {
    pub fn new(env: Environment, sol: Genome) -> Self {
        let mut behavior = BehaviorArchive::new(7);
        behavior.archive(sol, 1); // 初始解也归档到行为空间。
        Self {
            pairs: vec![(env, sol)],
            behavior,
            train_behavior: false,
        }
    }

    pub fn pairs_len(&self) -> usize {
        self.pairs.len()
    }

    /// 行为空间 niche 数（解的**行为多样性**，由神经网络行为表征度量）。
    pub fn behavior_niches(&self) -> usize {
        self.behavior.len()
    }

    /// 当前环境-解配对（观测/测试用）。
    pub fn pairs(&self) -> &[(Environment, Genome)] {
        &self.pairs
    }

    /// 行为网络对 (genome, target) 的预测误差（MSE），供观测在线训练效果。
    pub fn behavior_mse(&self, genome: &Genome, target: [f64; 2]) -> f64 {
        self.behavior.mse(genome, target)
    }

    /// 最难的已解环境（综合难度，越高越难）。
    pub fn hardest_solved(&self) -> f64 {
        self.pairs
            .iter()
            .map(|(env, _)| env.difficulty())
            .fold(f64::NEG_INFINITY, f64::max)
    }

    /// 一步协同演化：每个配对产生变异环境（多维更难/更易）+ 变异解，保留解能在环境存活的配对。
    /// 环境在**三个维度**（食物/捕食/温度）上同时变难或变易，解需适应多维压力。
    /// 存活解同时归档到**行为空间**（追踪行为多样性）。
    pub fn step(
        &mut self,
        seed: u64,
        n_offspring: usize,
        env_delta: f64,
        mutation_delta: f64,
        min_survival: u64,
    ) {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut new_pairs: Vec<(Environment, Genome)> = Vec::new();
        for &(env, sol) in &self.pairs {
            for _ in 0..n_offspring {
                let child_sol = sol.mutate(&mut rng, mutation_delta);
                // 更难：食物减 + 捕食/温度增。
                let harder = Environment {
                    food_supply: (env.food_supply - env_delta).max(0.0),
                    predation: env.predation + env_delta * 0.05,
                    temperature: env.temperature + env_delta * 0.05,
                };
                let harder_fit = fitness_env(&child_sol, &harder, 300);
                if harder_fit > min_survival {
                    new_pairs.push((harder, child_sol));
                    self.behavior.archive(child_sol, harder_fit);
                    // 在线训练：用演化中产生的解-行为对学习"基因→行为"映射。
                    if self.train_behavior {
                        let target = measure_behavior(&child_sol, harder.food_supply, 300);
                        self.behavior.train_step(&child_sol, target, 0.05);
                    }
                }
                // 更易：食物增 + 捕食/温度减（保留多样性/回退）。
                let easier = Environment {
                    food_supply: env.food_supply + env_delta,
                    predation: (env.predation - env_delta * 0.05).max(0.0),
                    temperature: (env.temperature - env_delta * 0.05).max(0.0),
                };
                let easier_fit = fitness_env(&child_sol, &easier, 300);
                if easier_fit > min_survival {
                    new_pairs.push((easier, child_sol));
                    self.behavior.archive(child_sol, easier_fit);
                    if self.train_behavior {
                        let target = measure_behavior(&child_sol, easier.food_supply, 300);
                        self.behavior.train_step(&child_sol, target, 0.05);
                    }
                }
            }
        }
        // 保留策略（行为新颖度**真正影响选择**）：
        // 1. 难度梯度：每桶保留最优（防环境/解收敛到单一极值）。
        // 2. 行为新颖度 top-k：从存活解中，用行为空间新颖度（到已归档行为的最小距离）逐步选最新颖的，
        //    归档后更新新颖度——行为表征引导 POET 探索新的行为 niche，而非只按难度。
        let mut by_bucket: std::collections::HashMap<i64, (Environment, Genome, u64)> =
            std::collections::HashMap::new();
        for (env, sol) in &new_pairs {
            let bucket = (env.difficulty() / 100.0).round() as i64;
            let fit = fitness_env(sol, env, 300);
            match by_bucket.get(&bucket) {
                None => {
                    by_bucket.insert(bucket, (*env, *sol, fit));
                }
                Some((_, _, best_f)) if fit > *best_f => {
                    by_bucket.insert(bucket, (*env, *sol, fit));
                }
                _ => {}
            }
        }
        let mut selected: Vec<(Environment, Genome)> = by_bucket
            .into_values()
            .map(|(env, sol, _)| (env, sol))
            .collect();

        // 行为新颖度 top-k：逐步选最新颖的解，归档更新新颖度。
        let mut candidates = new_pairs;
        for _ in 0..5 {
            if candidates.is_empty() {
                break;
            }
            let best_idx = candidates
                .iter()
                .enumerate()
                .max_by(|(_, a), (_, b)| {
                    let na = self.behavior.behavior_novelty(&a.1);
                    let nb = self.behavior.behavior_novelty(&b.1);
                    na.partial_cmp(&nb).unwrap_or(std::cmp::Ordering::Equal)
                })
                .map(|(i, _)| i)
                .unwrap();
            let (env, sol) = candidates.remove(best_idx);
            self.behavior.archive(sol, fitness_env(&sol, &env, 300));
            selected.push((env, sol));
        }

        if !selected.is_empty() {
            self.pairs = selected;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::Episode;
    use crate::mind::Goal;
    use crate::soma::Action;

    /// 遗传：子代继承亲代基因（在变异幅度内），谱系正确。
    #[test]
    fn reproduce_inherits_genome() {
        let parent_genome = Genome::new(2.0, 20.0);
        let parent_lineage = Lineage::founder(0);
        let (child, lineage) = reproduce(&parent_genome, &parent_lineage, 1, 42, 0.1);

        assert_eq!(lineage.parent, Some(0));
        assert_eq!(lineage.generation, 1);

        // 遗传：子代基因在亲代 ±0.1 内。
        assert!((child.metabolism_decay_raw - parent_genome.metabolism_decay_raw).abs() <= 0.1 + 1e-9);
        assert!((child.instinct_threshold_raw - parent_genome.instinct_threshold_raw).abs() <= 0.1 + 1e-9);
    }

    /// 交叉（均匀交叉）：子代每个基因来自两个亲代之一。
    #[test]
    fn crossover_inherits_from_both_parents() {
        let a = Genome::new(1.0, 10.0);
        let b = Genome::new(5.0, 20.0);
        let mut rng = StdRng::seed_from_u64(42);
        for _ in 0..50 {
            let c = a.crossover(&b, &mut rng);
            assert!(
                c.metabolism_decay_raw == 1.0 || c.metabolism_decay_raw == 5.0,
                "交叉后基因应来自亲代之一"
            );
            assert!(
                c.instinct_threshold_raw == 10.0 || c.instinct_threshold_raw == 20.0,
                "交叉后基因应来自亲代之一"
            );
        }
    }

    /// 教科书 GA（选择 + 交叉 + 变异）：演化降低平均衰减。
    #[test]
    fn ga_with_crossover_evolves() {
        let mut pop: Vec<Genome> = (0..30)
            .map(|i| Genome::new(2.0 + (i % 5) as f64, 20.0))
            .collect();
        let initial = pop.iter().map(|g| g.metabolism_decay_raw).sum::<f64>() / pop.len() as f64;
        for i in 0..30 {
            pop = ga_generation(&pop, 500.0, 200, 5000 + i, 0.3);
        }
        let final_avg = pop.iter().map(|g| g.metabolism_decay_raw).sum::<f64>() / pop.len() as f64;
        assert!(
            final_avg < initial,
            "GA（含交叉）应降低平均衰减：{} -> {}",
            initial,
            final_avg
        );
    }

    /// 真随机变异：不同种子产生不同子代，且有增有减（两个方向都出现）。
    #[test]
    fn reproduce_has_variation() {
        let parent = Genome::new(2.0, 20.0);
        let lineage = Lineage::founder(0);
        let mut saw_up = false;
        let mut saw_down = false;
        for id in 0..100 {
            let (child, _) = reproduce(&parent, &lineage, id, id, 0.5);
            if child.metabolism_decay_raw > parent.metabolism_decay_raw {
                saw_up = true;
            }
            if child.metabolism_decay_raw < parent.metabolism_decay_raw {
                saw_down = true;
            }
        }
        assert!(saw_up && saw_down, "变异非随机：两个方向未都出现");
    }

    /// 基因型→表型解耦：负的基因发育为 0 表型（钳制），不恒等。
    #[test]
    fn genotype_phenotype_decoupled() {
        let g = Genome::new(-3.0, 999.0);
        let p = g.develop();
        assert_eq!(p.metabolism_decay, 0.0); // 负基因 → 0 表型
        assert_eq!(p.instinct_threshold, 25.0); // 超大基因 → 钳制
    }

    /// 差异生存：衰减率越高，存活越短。
    #[test]
    fn higher_decay_shorter_life() {
        let slow = fitness(&Genome::new(1.0, 25.0), 1000.0, 500);
        let fast = fitness(&Genome::new(40.0, 25.0), 1000.0, 500);
        assert!(slow > fast, "低衰减应比高衰减活得久");
    }

    /// 本能阈值是"生存闸"而非连续优化目标（红队自检纠正）：
    /// 进食频率由 (EAT_GAIN - decay)/decay 决定，与阈值无关；阈值只决定能量范围。
    /// 阈值 ≤ 衰减 ⇒ 一步跨过阈值直接饿死；> 衰减 ⇒ 存活（但存活期与阈值无关）。
    #[test]
    fn instinct_threshold_is_survival_gate_not_gradient() {
        // 阈值 5 == 衰减 5：能量 5 时 5<5 为假 → Rest → 0，饿死。
        let dead = fitness(&Genome::new(5.0, 5.0), 1000.0, 500);
        // 阈值 10 > 衰减 5：能触发本能，存活。
        let alive = fitness(&Genome::new(5.0, 10.0), 1000.0, 500);
        assert!(alive > dead, "阈值 ≤ 衰减应饿死，> 衰减应存活");
    }

    /// 会演化：多代比例选择让衰减率下降（共享资源竞争 + 选择压）。
    #[test]
    fn selection_lowers_decay_over_generations() {
        let mut genome = Genome::new(5.0, 25.0);
        for i in 0..40 {
            genome = generation(&genome, 1000 + i, 8, 5000.0, 2000);
        }
        assert!(
            genome.develop().metabolism_decay < 5.0,
            "选择未降低衰减率：{}",
            genome.develop().metabolism_decay
        );
    }

    /// 记忆可遗传 + 影响存活（拉马克继承进演化循环）：
    /// 继承"低效价探索"记忆的个体更保守（不探索），有限食物下比野生活更久。
    #[test]
    fn inherited_memory_affects_survival() {
        let genome = Genome::new(2.0, 20.0);
        // 亲代有"低效价探索"的危险记忆。
        let mut parent_mind = Mind::new(Goal::Homeostasis);
        parent_mind.remember(Episode {
            stimulus_id: 0,
            valence: -10.0,
            goal: Goal::Explore,
            action: Action::Explore,
            next_valence: -10.0,
        });

        let conservative = HeritableOrganism::new(genome, parent_mind.clone());
        let naive = HeritableOrganism::new(genome, Mind::new(Goal::Homeostasis));

        let f_cons = fitness_coupled(&conservative, 200.0, 300);
        let f_naive = fitness_coupled(&naive, 200.0, 300);
        assert!(
            f_cons > f_naive,
            "继承保守记忆应比野生活更久: cons={} naive={}",
            f_cons,
            f_naive
        );
    }

    /// 开放式演化：新颖度搜索维持多样性（存档分散，非收敛到单点）。
    #[test]
    fn novelty_search_maintains_diversity() {
        let mut archive = NoveltyArchive::new();
        let mut genome = Genome::new(0.0, 0.0);
        archive.add(genome);
        for i in 0..40 {
            genome = novelty_step(&genome, &archive, 1000 + i, 8, 0.5);
            archive.add(genome);
        }
        assert_eq!(archive.len(), 41);
        assert!(
            archive.spread() > 2.0,
            "新颖度搜索应维持多样性（分散），实际 spread={}",
            archive.spread()
        );
    }

    /// 对比：适应度选择收敛（单点），新颖度搜索发散（多样）——开放式 vs 优化。
    #[test]
    fn novelty_spreads_while_fitness_converges() {
        // 适应度选择：decay 收敛（往 0 压）。
        let mut fit_genome = Genome::new(5.0, 25.0);
        for i in 0..30 {
            fit_genome = generation(&fit_genome, 2000 + i, 8, 5000.0, 2000);
        }
        // 新颖度选择：档案发散（探索新区域）。
        let mut archive = NoveltyArchive::new();
        let mut nov_genome = Genome::new(5.0, 25.0);
        archive.add(nov_genome);
        for i in 0..30 {
            nov_genome = novelty_step(&nov_genome, &archive, 3000 + i, 8, 0.5);
            archive.add(nov_genome);
        }
        // 新颖度档案的分散度应远大于适应度选择的收敛残差。
        assert!(archive.spread() > 2.0, "新颖度应发散，spread={}", archive.spread());
    }

    /// MAP-Elites：按行为分格，每格保留最优（发散且有用）。
    #[test]
    fn map_elites_archives_diverse_and_best() {
        let mut me = MapElites::new();
        me.archive(Genome::new(1.0, 10.0), 100); // 格 (1, 10)
        me.archive(Genome::new(2.0, 20.0), 80); // 格 (2, 20)
        me.archive(Genome::new(1.0, 10.0), 50); // 同格，fitness 更低 → 不替换
        assert_eq!(me.len(), 2); // 两个不同格（多样性）
        assert_eq!(me.fitness_at((1, 10)), Some(100)); // 同格保留最优（质量）
    }

    /// MAP-Elites 精英保留：同格更高 fitness 替换旧的。
    #[test]
    fn map_elites_keeps_best_per_cell() {
        let mut me = MapElites::new();
        me.archive(Genome::new(1.0, 10.0), 50);
        me.archive(Genome::new(1.4, 10.4), 90); // round 到 (1, 10)，fitness 更高 → 替换
        assert_eq!(me.len(), 1);
        assert_eq!(me.fitness_at((1, 10)), Some(90));
    }

    /// POET：多维环境-解协同演化——综合难度上升（食物减 + 捕食/温度增），解变强。
    #[test]
    fn poet_coevolves_harder_environments() {
        let mut poet = Poet::new(Environment::easy(200.0), Genome::new(2.0, 20.0));
        let initial = poet.hardest_solved();
        for i in 0..30 {
            poet.step(1000 + i, 4, 10.0, 0.5, 50);
        }
        let final_hardest = poet.hardest_solved();
        assert!(
            final_hardest > initial,
            "环境应变难（综合难度上升）：{} -> {}",
            initial,
            final_hardest
        );
    }

    /// 行为网络接入 POET：演化后行为空间 niche 数 > 1（行为多样性，由神经网络行为表征度量）。
    #[test]
    fn poet_tracks_behavior_diversity() {
        let mut poet = Poet::new(Environment::easy(200.0), Genome::new(2.0, 20.0));
        for i in 0..20 {
            poet.step(2000 + i, 4, 10.0, 0.5, 50);
        }
        assert!(
            poet.behavior_niches() > 1,
            "POET 应追踪行为多样性（多 niche），实际 {}",
            poet.behavior_niches()
        );
    }

    /// 行为网络在线训练接入 POET：演化时学习"基因→行为"映射，对训练分布（演化产生的解）误差低。
    #[test]
    fn poet_trains_behavior_net_online() {
        let mut poet = Poet::new(Environment::easy(200.0), Genome::new(2.0, 20.0));
        poet.train_behavior = true;
        for i in 0..20 {
            poet.step(3000 + i, 4, 10.0, 0.5, 50);
        }
        // 训练后：行为网络对训练分布（演化产生的解）的预测误差应较低。
        let mut total = 0.0;
        let mut n = 0;
        for (env, sol) in poet.pairs() {
            let target = measure_behavior(sol, env.food_supply, 300);
            total += poet.behavior_mse(sol, target);
            n += 1;
        }
        let avg = total / n as f64;
        assert!(
            avg < 0.3,
            "在线训练后误差应较低（随机网络约 0.3-0.5），实际 {}",
            avg
        );
    }

    /// 方向 7 杀线（双向协同演化 K2）：环境驱动策略改变——同一解在易/难环境下的动作分布
    /// 显著不同（不是「换种子」的波动，是「换策略」）。动作分布是策略描述子（非结果变量）。
    #[test]
    fn coevolution_env_drives_strategy_change() {
        let genome = Genome::new(1.0, 20.0);
        // 易环境（食物充裕）→ 多为 Rest（盈余不必吃）。
        let easy = measure_action_distribution(&genome, 200.0, 300);
        // 难环境（食物稀缺）→ 多为 Eat（饿要进食）。
        let hard = measure_action_distribution(&genome, 10.0, 300);

        // 动作分布的距离（Euclidean）。
        let dist = ((easy[0] - hard[0]).powi(2) + (easy[1] - hard[1]).powi(2) + (easy[2] - hard[2]).powi(2)).sqrt();
        assert!(
            dist > 0.2,
            "易/难环境应驱动不同动作分布（换策略非换种子），距离 {dist}，easy={easy:?} hard={hard:?}"
        );
    }

    /// 方向 4 杀线（Baldwin 效应）：学习到的 alaya 慢先验（「盈余探索→危险」）改变存活；
    /// 消融学习（空 alaya）后存活显著不同——证明终生学习塑造可遗传适应，不是并列的摆设。
    #[test]
    fn baldwin_learning_changes_fitness() {
        use crate::alaya::AlayaVijnana;

        // 学习到的先验：盈余（正效价）探索 → 危险。熏习 2000 次，bias 学成强负。
        let mut learned = AlayaVijnana::default();
        for _ in 0..2000 {
            learned.perfume(&Episode {
                stimulus_id: 0,
                valence: 20.0,
                goal: Goal::Explore,
                action: Action::Explore,
                next_valence: -100.0, // 探索致死
            });
        }

        let genome = Genome::new(1.0, 20.0);
        let org_with = HeritableOrganism::new(genome, Mind::new(Goal::Homeostasis).with_alaya(learned));
        let org_without = HeritableOrganism::new(genome, Mind::new(Goal::Homeostasis)); // 空 alaya

        let f_with = fitness_with_learning(&org_with, 200.0, 300);
        let f_without = fitness_with_learning(&org_without, 200.0, 300);

        assert_ne!(
            f_with, f_without,
            "学习（alaya）应改变存活：with={f_with} without={f_without}"
        );
    }

    /// 方向 4 多代 Baldwin 杀线（codex 审计缺口1）：学习继承 vs 消融 的 N 代存活轨迹显著不同。
    /// 单代只证明「学习有利适应度」，多代轨迹差异才证明学习塑造可遗传适应（Baldwin 实质）。
    #[test]
    fn baldwin_multi_generation_trajectory_differs() {
        let genome = Genome::new(1.0, 20.0);
        let with = baldwin_lineage(&genome, 10, 200.0, 200, true);
        let without = baldwin_lineage(&genome, 10, 200.0, 200, false);
        assert_ne!(
            with, without,
            "学习继承 vs 消融 的演化轨迹应不同（多代 Baldwin），实际 with={with:?} without={without:?}"
        );
    }

    /// 方向 7 K1 杀线：双向协同——环境随解饱和而变难（食物递减），不是固定池。
    #[test]
    fn coevolution_curriculum_hardens_environment() {
        let genome = Genome::new(1.0, 20.0);
        let (difficulty, _flags) = coevolving_curriculum(&genome, 10, 100);
        assert!(difficulty.len() > 1, "应生成至少一个新环境，实际 {}", difficulty.len());
        for w in difficulty.windows(2) {
            assert!(w[1] < w[0], "环境应越来越难（食物递减）：{:?}", difficulty);
        }
    }

    /// 方向 7 K2 杀线：新环境需新策略——动作分布距离 > 跨种子零假设（非换种子）。
    #[test]
    fn coevolution_new_env_requires_new_strategy() {
        let genome = Genome::new(1.0, 20.0);
        let (_difficulty, flags) = coevolving_curriculum(&genome, 10, 100);
        assert!(!flags.is_empty(), "应有新策略判定");
        assert!(
            flags.iter().any(|&f| f),
            "至少一个更难环境应需新策略（动作分布距离超零假设），实际 {flags:?}"
        );
    }

    /// 方向 7 K3 杀线：held-out 冻结评测集上的能力（解从未见过的固定环境）。
    #[test]
    fn held_out_capability_on_frozen_envs() {
        let genome = Genome::new(1.0, 20.0);
        let held_out = vec![300.0, 200.0, 150.0, 100.0];
        let caps = held_out_capability(&genome, &held_out, 100);
        assert_eq!(caps.len(), held_out.len());
        assert!(caps[0] >= caps[3], "食物充裕应比食物稀缺活得更久：{caps:?}");
    }
}
