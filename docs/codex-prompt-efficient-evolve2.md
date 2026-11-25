你是对抗评审（第二路）。不放水。逐条结论，末行 VERDICT=PASS/FAIL。

背景：上一轮你审「把压缩腿接进真实进化」给了 FAIL，主要设计缺陷：
A 别升 HeritableOrganism、继续演化 Genome；B 死候选 (0, cost≈0) 必然非支配要加可行性门；
C 两段评估；D 杀线要 ON vs OFF + 置换对照；E 状态隔离。
（另：你当时读不到 D:\game\game\Life，核验落在 cyber-life-rust；本轮把关键源码贴进来，请你直接看这段。）

已实现（贴源码）：

```rust
// evolve.rs —— 从基因组发育出完整活体（soma + mind，order 从基因继承），实测 (存活, 成本)
pub fn fitness_efficient_genome(genome: &Genome, food_supply: f64, max_ticks: u64) -> (u64, u64) {
    let pheno = genome.develop();
    let mut c = Coupling::new(50.0);
    c.metabolism_decay = pheno.metabolism_decay;
    c.soma.modulate_instinct(pheno.instinct_threshold);
    c.mind = c.mind.with_generative_order(pheno.generative_order);
    let mut ledger = funded_ledger(food_supply);
    let mut ticks = 0;
    for _ in 0..max_ticks {
        if c.soma.is_dead() { break; }
        let mut tap = ledger.tap();
        c.step(&mut tap);
        ticks += 1;
    }
    (ticks, c.mind.total_ops())
}

// evolve.rs —— 高效演化一代：Genome 变异，实测 (存活,成本)，帕累托前沿选择
pub fn generation_efficient(parent: &Genome, seed: u64, n_offspring: usize, food_supply: f64, max_ticks: u64) -> Genome {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut genomes: Vec<Genome> = (0..n_offspring).map(|_| parent.mutate(&mut rng, 0.5)).collect();
    genomes.push(*parent);
    let fitness: Vec<(u64, u64)> = genomes.iter().map(|g| {
        let (s, c) = fitness_efficient_genome(g, food_supply, max_ticks);
        if s == 0 { (0, u64::MAX) } else { (s, c) }   // 可行性门：死候选成本=MAX，被所有存活者支配
    }).collect();
    let ranks = pareto_ranks(&fitness);
    let mut order: Vec<usize> = (0..genomes.len()).collect();
    order.sort_by_key(|&i| (ranks[i], fitness[i].1));
    if fitness[order[0]].0 == 0 { *parent } else { genomes[order[0]] }
}
```

对账上一轮五条：
- A：继续演化 Genome（不升 HeritableOrganism），mind 的 order 从 `generative_order_raw` 基因发育继承。✓
- B：可行性门——死候选 `(0, u64::MAX)` 被任何存活者支配（surv≥0 且 cost≤MAX 且 surv>0），不会霸占前沿。✓
- C：暂用单段评估（全 FEP + 计数），未做「先存活粗筛再算成本」的性能优化——成本是计数器、增量小，留作后续优化。✗(性能项)
- D：杀线测试 `generation_efficient_compresses_order_vs_survival_only`：cost-ON（generation_efficient）order 8→1、cost 8778→1197、surv=200；cost-OFF（旧 generation 纯存活）order 8→7、cost 8778、surv=200。✓（但**置换对照未做**——见下）
- E：状态隔离——`predict_counted`/`ops` 是 `Mind` 实例内 `Cell<u64>`，每个 `fitness_efficient_genome` 新建 Coupling+Mind，计数从 0 起，无全局状态。✓

全仓 181 测试 0 失败（cost_mainline 8 条）。

逐条裁决（PASS/FAIL + 承重杀线）：
1. 死候选可行性门（cost=u64::MAX）是否正确？有没有边界情况漏掉（如两个存活候选 cost 都接近 MAX）？
2. 命题D 的**置换对照**没做——cost 与 order 是确定性同源（cost∝order），置换会不会是多余的？还是必须补？（给唯一判定）
3. 单段评估（没做两段粗筛）在当前规模下是否可接受？还是承重杀线必须补？
4. `generation_efficient` 里 `if fitness[order[0]].0 == 0 { *parent }` 回退亲代，在「全部子代都死」时是否引入了「亲代永续」的假象（掩盖真实死亡）？怎么算诚实？

末行 VERDICT=PASS/FAIL。
