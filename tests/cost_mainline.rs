//! 主线承重杀线测试：实测认知成本 → 帕累托 fitness → 选择压缩。
//! 覆盖 codex 双审要求：命题D（op count 单调）、命题B（存活平坦）、
//! 命题E（cost-OFF 选择对照 + cost-ON 补刀 + 对称/反射边界）。

use life::evolve::{
    fitness_coupled, fitness_efficient, fitness_efficient_genome, generation_efficient,
    generation_efficient_survival_only, pareto_dominates, pareto_ranks, Genome, HeritableOrganism,
};
use life::generative::GenerativeModel;
use life::mind::{Goal, Mind};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

fn median_order(pop: &[Genome]) -> u8 {
    let mut orders: Vec<u8> = pop.iter().map(|g| g.develop().generative_order).collect();
    orders.sort_unstable();
    orders[orders.len() / 2]
}

/// 中位 order 基因组的 (存活, 实测成本)——保证报告的成本与报告的 order 对应同一基因。
fn median_eval(pop: &[Genome], food: f64, ticks: u64) -> (u8, u64, u64) {
    let o = median_order(pop);
    let g = *pop
        .iter()
        .find(|g| g.develop().generative_order == o)
        .expect("中位 order 基因组应存在");
    let org = HeritableOrganism::new(g, Mind::new(Goal::Homeostasis));
    let (s, c) = fitness_efficient(&org, food, ticks);
    (o, s, c)
}

/// 命题D：真实操作数严格随 order 递增（predict_counted 逐条计数：order=1→3，order=k≥2→3k+1）。
#[test]
fn predict_ops_strictly_increases_with_order() {
    let mut prev = 0u64;
    for order in 1..=8u8 {
        let (_, ops) = GenerativeModel::new(1.0, 1.0)
            .with_order(order)
            .predict_counted(0.0, 0.0);
        let expect = if order == 1 { 3 } else { 3 * order as u64 + 1 };
        assert_eq!(ops, expect, "order={order} 的真实 op count 应 = {expect}");
        assert!(ops > prev, "op count 应严格随 order 递增");
        prev = ops;
    }
}

/// 命题B 杀线：存活对 order 平坦（纯存活控制组，扫 order=1..8，无 NaN、无显著退化）。
/// 用部分存活的食物量（非 10000 全满），让「平坦」落在非平凡存活值上（弱刺激的债）。
#[test]
fn survival_flat_across_order_no_nan() {
    let mut survivals = Vec::new();
    for order in 1..=8u8 {
        let genome = Genome::new_with_order(2.0, 20.0, order);
        let org = HeritableOrganism::new(genome, Mind::new(Goal::Homeostasis));
        let (ticks, _) = fitness_efficient(&org, 200.0, 200);
        assert!(ticks > 0, "order={order} 存活为 0");
        survivals.push(ticks);
    }
    let min = *survivals.iter().min().unwrap();
    let max = *survivals.iter().max().unwrap();
    println!("存活跨 order（food=200，部分存活）：{survivals:?}");
    // 存活应部分（< 满 200）且跨 order 平坦（<10% 差）。
    assert!(
        max < 200,
        "food=200 应给出部分存活（非全满），实际 {max}"
    );
    assert!(
        (max - min) as f64 / (max.max(1) as f64) < 0.10,
        "存活随 order 退化（命题B 前提不成立）：{survivals:?}"
    );
}

/// 命题E 消融（cost-OFF 选择对照）：与 cost-ON 同一套选择循环，但 cost 系数=0（纯存活）。
/// 多种子断言：纯存活下 order 停在反射边界的平稳分布（均匀[1,8] 中位≈4.5），不塌到 cost-ON 的 1。
#[test]
fn pure_survival_selection_does_not_compress_order() {
    let mut medians = Vec::new();
    for seed in [7u64, 13, 29, 41] {
        let mut rng = StdRng::seed_from_u64(seed);
        // 初始 order 均匀 [1,8]（起点即反射边界的平稳分布，中位 5）。
        let mut pop: Vec<Genome> = (0..64)
            .map(|i| Genome::new_with_order(2.0, 20.0, (1 + i % 8) as u8))
            .collect();

        for _ in 0..40 {
            // 同一套选择循环（评分 → 排序 → 取 top32 → 变异），但 fitness=纯存活（cost 系数=0）。
            let mut scored: Vec<(u64, u64, Genome)> = pop
                .iter()
                .map(|g| {
                    let org = HeritableOrganism::new(*g, Mind::new(Goal::Homeostasis));
                    let s = fitness_coupled(&org, 10_000.0, 200);
                    (s, rng.gen_range(0..1_000_000u64), *g)
                })
                .collect();
            scored.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.cmp(&a.1)));
            let parents: Vec<Genome> = scored[..32].iter().map(|&(_, _, g)| g).collect();
            let mut next = Vec::with_capacity(64);
            for &p in &parents {
                next.push(p);
                next.push(p.mutate(&mut rng, 0.5));
            }
            pop = next;
        }
        medians.push(median_order(&pop) as f64);
    }

    let avg = medians.iter().sum::<f64>() / medians.len() as f64;
    println!("cost-OFF 中位（4 种子）: {medians:?} 均值 {avg:.1}");
    // 中性漂移应停在平稳分布（均匀[1,8] 中位 4.5），不塌到 cost-ON 的 1。
    assert!(
        avg >= 4.0,
        "纯存活选择也塌向最小值（成本项未生效却压缩，假阳性）：均值 {avg:.1}"
    );
}

/// 命题E 补刀（cost-ON）：帕累托 fitness（存活下限 + 成本最小化）下，
/// 匹配存活下 order 压缩、实测成本代际降 ≥20%。
#[test]
fn cost_term_compresses_order_at_matched_survival() {
    const FLOOR: u64 = 200;
    let mut rng = StdRng::seed_from_u64(11);
    let mut pop: Vec<Genome> = (0..64)
        .map(|i| Genome::new_with_order(2.0, 20.0, (1 + i % 8) as u8))
        .collect();

    let (o0, s0, cost0) = median_eval(&pop, 10_000.0, 200);
    assert!(s0 >= FLOOR, "初始存活未达下限，测试前提不成立");

    for _ in 0..40 {
        // 帕累托前沿选择：非支配排序（rank 升序），同 rank 内成本升序。
        let fitness: Vec<(u64, u64)> = pop
            .iter()
            .map(|g| {
                let org = HeritableOrganism::new(*g, Mind::new(Goal::Homeostasis));
                fitness_efficient(&org, 10_000.0, 200)
            })
            .collect();
        let ranks = pareto_ranks(&fitness);
        let mut scored: Vec<((usize, u64), Genome)> = pop
            .iter()
            .enumerate()
            .map(|(i, g)| ((ranks[i], fitness[i].1), *g))
            .collect();
        scored.sort_by_key(|(k, _)| *k);
        let parents: Vec<Genome> = scored[..32].iter().map(|&(_, g)| g).collect();
        let mut next = Vec::with_capacity(64);
        for &p in &parents {
            next.push(p);
            next.push(p.mutate(&mut rng, 1.0));
        }
        pop = next;
    }

    let (o1, s1, cost1) = median_eval(&pop, 10_000.0, 200);

    assert!(s1 >= FLOOR, "末代存活低于下限：{s1} < {FLOOR}");
    let drop = 1.0 - cost1 as f64 / cost0 as f64;
    println!(
        "order: {o0} -> {o1} | 存活: {s0} -> {s1} | 实测成本(ops): {cost0} -> {cost1} | 降幅 {:.1}%",
        drop * 100.0
    );
    assert!(o1 < o0, "order 未压缩：{o0} -> {o1}");
    // 与 cost-OFF（中位 ≈4.5）拉开差距：cost-ON 应塌到最小值附近。
    assert!(o1 <= 2, "order 未塌到最小值：{o0} -> {o1}");
    assert!(drop >= 0.20, "成本降幅不足 20%：{:.1}%", drop * 100.0);
}

/// 命题D：压缩腿接进真实进化循环（generation_efficient）——cost-ON 压 order，cost-OFF 不压。
/// 用旧 `generation`（纯存活，只演化 Genome）做 cost-OFF 对照，同起点同参数。
#[test]
fn generation_efficient_compresses_order_vs_survival_only() {
    // cost-ON：generation_efficient（帕累托：存活 + 实测成本）。
    let mut g_on = Genome::new_with_order(2.0, 20.0, 8);
    for gi in 0..30 {
        g_on = generation_efficient(&g_on, 1000 + gi as u64, 32, 10_000.0, 200)
            .expect("不应灭绝");
    }
    let on_order = g_on.develop().generative_order;
    let (on_surv, on_cost) = fitness_efficient_genome(&g_on, 10_000.0, 200);

    // cost-OFF：同回路 survival_only（同一变异 + 同一评估，但只按存活选择，不碰成本）。
    let mut g_off = Genome::new_with_order(2.0, 20.0, 8);
    for gi in 0..30 {
        g_off = generation_efficient_survival_only(&g_off, 2000 + gi as u64, 32, 10_000.0, 200)
            .expect("不应灭绝");
    }
    let off_order = g_off.develop().generative_order;
    let (off_surv, off_cost) = fitness_efficient_genome(&g_off, 10_000.0, 200);

    println!(
        "cost-ON: order={on_order} surv={on_surv} cost={on_cost} | cost-OFF: order={off_order} surv={off_surv} cost={off_cost}"
    );
    // 存活不退化（两者都应活满）。
    assert!(on_surv >= 200, "cost-ON 存活退化：{on_surv}");
    assert!(off_surv >= 200, "cost-OFF 存活退化：{off_surv}");
    // 成本项在真实循环里压缩 order：cost-ON 压到低 order，cost-OFF 中性漂移不压。
    assert!(
        on_order < off_order,
        "成本项未压缩 order：cost-ON={on_order} vs cost-OFF={off_order}"
    );
}

/// 命题D 置换对照：cost 标签反序（与 order 解耦成负相关）后，order 不应再压缩。
/// 拆穿「cost∝order 同义反复」：若压缩消失，证明压缩归因于 cost-order 关联（成本项在干活）。
#[test]
fn permuted_cost_does_not_compress_order() {
    let mut g = Genome::new_with_order(2.0, 20.0, 8);
    for gi in 0..30 {
        let mut rng = StdRng::seed_from_u64(3000 + gi as u64);
        let mut genomes: Vec<Genome> = (0..32).map(|_| g.mutate(&mut rng, 0.5)).collect();
        genomes.push(g);
        let mut fit: Vec<(u64, u64)> = genomes
            .iter()
            .map(|gg| {
                let (s, c) = fitness_efficient_genome(gg, 10_000.0, 200);
                if s < 200 {
                    (0, u64::MAX)
                } else {
                    (s, c)
                }
            })
            .collect();
        // 反序置换 cost：最低 cost 标签给最高 order 的候选（cost 与 order 解耦成负相关）。
        let orig: Vec<u64> = fit.iter().map(|(_, c)| *c).collect();
        let n = fit.len();
        for i in 0..n {
            fit[i].1 = orig[n - 1 - i];
        }
        let ranks = pareto_ranks(&fit);
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by_key(|&i| (ranks[i], fit[i].1));
        g = if fit[order[0]].0 == 0 { g } else { genomes[order[0]] };
    }
    let perm_order = g.develop().generative_order;
    println!("置换对照 order={perm_order}（cost 解耦后中性漂移，不塌到 1）");
    // cost 与 order 解耦后，「最小化 cost」不再等价于「最小化 order」→ order 中性漂移，
    // 不塌到 cost-ON 的 1。判据：不塌到 1（cost-ON 是 1，置换是 ≥3）。
    assert!(
        perm_order >= 3,
        "置换后 order 仍塌到 1（压缩非 cost-order 关联所致）：{perm_order}"
    );
}

/// 命题E：突变算子对称（单步均值无偏）。
#[test]
fn mutation_is_symmetric_no_downward_bias() {
    let mut rng = StdRng::seed_from_u64(3);
    let base = Genome::new_with_order(2.0, 20.0, 4);
    let n = 10_000;
    let mut sum = 0.0;
    for _ in 0..n {
        let m = base.mutate(&mut rng, 1.0);
        sum += m.generative_order_raw as f64;
    }
    let mean = sum / n as f64;
    assert!(
        (mean - 4.0).abs() < 0.02,
        "突变有向下偏置：order 均值 {mean} ≠ 4.0"
    );
}

/// 命题E：反射边界（非吸收）——平稳分布均匀，每阶占用 ≈1/8。
/// 「均值无偏」检不出边界吸收，这条检：从 order=1 出发反复变异，各阶占用应均分。
#[test]
fn boundary_is_reflecting_uniform_stationary() {
    let mut rng = StdRng::seed_from_u64(5);
    let mut g = Genome::new_with_order(2.0, 20.0, 1);
    let mut occupancy = [0u64; 8];
    const N: u64 = 100_000;
    for _ in 0..N {
        g = g.mutate(&mut rng, 0.5);
        occupancy[(g.generative_order_raw - 1) as usize] += 1;
    }
    for o in 0..8 {
        let frac = occupancy[o] as f64 / N as f64;
        assert!(
            (frac - 1.0 / 8.0).abs() < 0.02,
            "order={} 占用 {:.3} 偏离 1/8（存在吸收边界）",
            o + 1,
            frac
        );
    }
}

/// 帕累托支配 + 非支配排序正确性（替代纯比值 fitness，防退化）。
#[test]
fn pareto_front_is_correct() {
    // 支配：存活≥ 且 成本≤ 且至少一维严格。
    assert!(pareto_dominates((10, 5), (10, 8)), "同存活低成本应支配");
    assert!(pareto_dominates((10, 5), (9, 5)), "高存活同成本应支配");
    assert!(!pareto_dominates((10, 8), (9, 5)), "低存活高成本不应支配高存活低成本");
    assert!(!pareto_dominates((10, 5), (10, 5)), "相等不支配");

    // 三者互不支配 → 同在前沿（rank 0）。
    let f = vec![(10u64, 5u64), (9u64, 4u64), (11u64, 6u64)];
    assert_eq!(pareto_ranks(&f), vec![0, 0, 0]);

    // 支配链 (10,5) ≻ (9,6) ≻ (8,7) → rank 0,1,2。
    let f2 = vec![(10u64, 5u64), (9u64, 6u64), (8u64, 7u64)];
    assert_eq!(pareto_ranks(&f2), vec![0, 1, 2]);
}

/// 命题D bench 旁证：墙钟与 op count 相关性 |r|≥0.9。
/// 墙钟会抖、跨机不可复现，只能作 bench 旁证，不进 CI（#[ignore] 手动跑）。
/// 作用：给「3×order 是真实消耗」一个外部锚点，防编译器优化/循环开销架空 op 模型。
#[test]
#[ignore]
fn wall_clock_correlates_with_ops() {
    use std::hint::black_box;
    use std::time::Instant;

    const ITERS: u64 = 5_000_000;
    let mut points: Vec<(f64, f64)> = Vec::new(); // (真实 ops, wall_ns)
    for order in 1..=8u8 {
        let m = GenerativeModel::new(1.0, 1.0).with_order(order);
        let real_ops = m.predict_counted(0.0, 0.0).1 as f64;
        let t = Instant::now();
        let mut acc = 0.0;
        for i in 0..ITERS {
            acc += m.predict((i % 200) as f64 - 100.0, 0.5);
        }
        black_box(acc);
        points.push((real_ops, t.elapsed().as_nanos() as f64));
    }

    let n = points.len() as f64;
    let mx = points.iter().map(|(x, _)| x).sum::<f64>() / n;
    let my = points.iter().map(|(_, y)| y).sum::<f64>() / n;
    let cov = points.iter().map(|(x, y)| (x - mx) * (y - my)).sum::<f64>();
    let vx = points.iter().map(|(x, _)| (x - mx).powi(2)).sum::<f64>();
    let vy = points.iter().map(|(_, y)| (y - my).powi(2)).sum::<f64>();
    let r = cov / (vx * vy).sqrt();

    println!("墙钟-ops 相关 r = {r:.4} | (ops, ns) = {points:?}");
    assert!(r.abs() >= 0.9, "墙钟与 op count 相关性不足 |r|={r:.4} < 0.9");
}
