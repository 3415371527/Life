//! 承重杀线原型（进主线前验证）：
//! 实测认知成本 → 接进 fitness → 选择压缩 → 成本代际降 ≥20%，全程纯 f64、零 LLM/API。
//!
//! 命题锚（codex 双审结论）：
//! - 食物供「准确腿」（它是 FEP 要预测的内感受目标）；
//! - 算力供「压缩腿」（复杂度项要真实，稀缺资源必须与计算成本同源）。
//! 本文件只证「压缩腿」的杀线成立：把认知的真实操作数计量出来、接进 fitness，
//! 选择就会在同一精度下把成本压下来——不换架构、不接 LLM、不动纯 f64 本体。
//!
//! 杀线判据（codex 命题 E 的承重杀线）：
//! 匹配准确率下，实测成本代际降 ≥20%，且全程零 LLM/API 调用。
//! 注意：fitness 不用「accuracy/cost」纯比值（codex 警告：会退化成平凡任务爆表），
//! 改用「准确率下限 + 成本最小化」（帕累托口径）。

use std::cmp::Ordering;
use std::time::Instant;

/// 一次计算实测到的成本：操作数（FLOPs 代理，确定性，可复现杀线）+ 墙钟（真实消耗旁证）。
#[derive(Debug, Clone, Copy)]
struct Cost {
    ops: u64,
    wall_ns: u128,
}

/// 真值：K_TRUE 项傅里叶级数（有限复杂度，系数 1/(2j+1) 递减）。
/// 有限项 = 一个清晰的「真实复杂度」，超过它纯属多花算力、不多换精度。
const K_TRUE: usize = 10;

fn true_value(x: f64) -> f64 {
    (0..K_TRUE)
        .map(|j| {
            let n = (2 * j + 1) as f64;
            (1.0 / n) * (n * x).sin()
        })
        .sum()
}

/// 候选：k 项截断傅里叶。k < K_TRUE 欠拟合；k >= K_TRUE 全准；k 越大越贵。
fn predict(x: f64, k: usize) -> (f64, Cost) {
    let ops = (k as u64) * 3; // 每项：sin + 乘 + 加 = 3 次真实算术操作
    let t = Instant::now();
    let v = (0..k)
        .map(|j| {
            let n = (2 * j + 1) as f64;
            (1.0 / n) * (n * x).sin()
        })
        .sum();
    let wall_ns = t.elapsed().as_nanos();
    (v, Cost { ops, wall_ns })
}

/// 精度（R²）+ N 个采样点上的实测总成本。
fn evaluate(k: usize) -> (f64, Cost) {
    const N: usize = 64;
    let mut sse = 0.0;
    let mut sst = 0.0;
    let mut ops = 0u64;
    let mut wall = 0u128;
    for i in 0..N {
        let x = (i as f64 / N as f64) * std::f64::consts::TAU;
        let (pred, c) = predict(x, k);
        let truth = true_value(x);
        sse += (pred - truth).powi(2);
        sst += truth.powi(2);
        ops += c.ops;
        wall += c.wall_ns;
    }
    (1.0 - sse / sst.max(1e-12), Cost { ops, wall_ns: wall })
}

/// 匹配准确率下限：达到它才算「合格」，之后只比谁更省。
const ACC_FLOOR: f64 = 0.99;

/// fitness（帕累托口径）：达标者按「成本越低越好」，未达标者按「准确率越高越好」，
/// 且达标者恒高于未达标者（避免纯比值退化成选最便宜的平凡模型）。
fn fitness(a: f64, cost_ops: u64) -> f64 {
    if a >= ACC_FLOOR {
        1.0 + 1.0 / (1.0 + cost_ops as f64)
    } else {
        a
    }
}

fn median_k(p: &[usize]) -> usize {
    let mut s = p.to_vec();
    s.sort_unstable();
    s[s.len() / 2]
}

#[test]
fn cost_drops_at_matched_accuracy_across_generations() {
    const POP: usize = 64;
    const GENS: usize = 40;
    const K_MIN: usize = 2;
    const K_MAX: usize = 120;

    // 初始种群：k 在 [2, 120] 均匀铺开（含欠拟合的低 k 与过拟合的高 k）。
    let mut pop: Vec<usize> = (0..POP)
        .map(|i| K_MIN + i * (K_MAX - K_MIN) / (POP - 1))
        .collect();

    let k0 = median_k(&pop);
    let (acc0, cost0) = evaluate(k0);

    // 进化：fitness = 准确率下限 + 实测成本最小化。
    for _ in 0..GENS {
        let mut scored: Vec<(f64, usize)> = pop
            .iter()
            .map(|&k| {
                let (a, c) = evaluate(k);
                (fitness(a, c.ops), k)
            })
            .collect();
        scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(Ordering::Equal));
        let parents: Vec<usize> = scored[..POP / 2].iter().map(|&(_, k)| k).collect();
        let mut next = Vec::with_capacity(POP);
        for (i, &pk) in parents.iter().enumerate() {
            next.push(pk);
            let delta = ((i * 3 + pk) % 9) as isize - 4;
            let child = ((pk as isize + delta).max(K_MIN as isize).min(K_MAX as isize)) as usize;
            next.push(child);
        }
        pop = next;
    }

    let k1 = median_k(&pop);
    let (acc1, cost1) = evaluate(k1);

    // 匹配准确率：末代仍达下限（不准降级）。
    assert!(
        acc1 >= ACC_FLOOR,
        "末代精度低于下限：{acc1:.4} < {ACC_FLOOR}"
    );

    // 成本代际降 ≥20%（实测 ops，确定性；墙钟只做旁证）。
    let drop = 1.0 - cost1.ops as f64 / cost0.ops as f64;
    println!(
        "k: {k0} -> {k1} | 精度: {acc0:.4} -> {acc1:.4} | 实测成本(ops): {} -> {} | 墙钟(ns): {} -> {} | 降幅 {:.1}%",
        cost0.ops, cost1.ops, cost0.wall_ns, cost1.wall_ns, drop * 100.0
    );
    assert!(drop >= 0.20, "成本降幅不足 20%：{:.1}%", drop * 100.0);
}
