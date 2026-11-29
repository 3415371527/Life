//! 干净 r(m)/r(T) 测量（codex L1 审 ②：不预设 fitness 轴，先测净复制率，反推哪个字段驱动 r）。
//!
//! 修掉三个 confound：① g<m 净亏损（INJECT_UNIFORM=0.5 ≥ m_max=0.5）② 500 种子能量（改小种子=T）
//! ③ n>500 提前截断（跑固定窗口不截断）。多种子 + CI，同时扫代谢率 m 和阈值 T。

use life::cellflesh::*;

/// 干净测量参数：均匀注入 0.5（≥ METABOLIC_MAX=0.5），细胞净增益。
#[allow(non_camel_case_types)]
pub struct PR;
impl Params for PR {
    const GRID: usize = 64;
    const R_INJECT: f64 = 1.0;
    const R_DECAY: f64 = 0.001;
    const D: f64 = 0.5;
    const MU: f64 = 0.0; // 只测净复制率，无突变
    const INJECT_UNIFORM: f64 = 0.5;
}

/// 测净复制率 r = ln(N_target)/time（指数期：跑到 N_target 格，记录时间）。
/// 种子 1 格，能量 = threshold（小种子非 500）。
fn measure_r<P: Params>(genome: Genome, n_target: usize, seed: u64) -> f64 {
    let mut grid = Grid::<P>::new();
    let si = Grid::<P>::idx(P::GRID / 2, P::GRID / 2);
    grid.state[si] = CellState::Structure;
    grid.genome[si] = Some(genome);
    grid.lineage[si] = Some(0);
    grid.energy[si] = genome.replicate_threshold();
    let mut ledger = Ledger::default();
    let mut rng = SplitMix64::new(seed);
    let mut next = || rng.next();
    let mut t = 0u64;
    while t < 100_000 {
        tick_world(&mut grid, &mut ledger, &mut next);
        t += 1;
        let n = living_count(&grid);
        if n >= n_target {
            break;
        }
        if n == 0 {
            return 0.0; // 灭绝
        }
    }
    let n = living_count(&grid) as f64;
    if n < 2.0 {
        0.0
    } else {
        n.ln() / t as f64
    }
}

/// 多种子测 r，返回 (mean, std, n_valid)。
/// CPU 档：跨种子并行（par_map），每种子独立 RNG，结果与串行逐 bit 相同。
fn measure_r_multi<P: Params>(genome: Genome, n_target: usize, n_seeds: u64, threads: usize) -> (f64, f64, u64) {
    let vals: Vec<f64> = par_map(n_seeds, threads, |s| measure_r::<P>(genome, n_target, s))
        .into_iter()
        .filter(|&r| r > 0.0)
        .collect();
    let n = vals.len() as u64;
    if n == 0 {
        return (0.0, 0.0, 0);
    }
    let mean = vals.iter().sum::<f64>() / n as f64;
    let var = vals.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / n as f64;
    (mean, var.sqrt(), n)
}

fn main() {
    const N_TARGET: usize = 100; // 指数期目标（低密度，未饱和）
    const N_SEEDS: u64 = 20;

    let args: Vec<String> = std::env::args().collect();
    let threads = threads_from_args(&args);
    println!("# CPU 档（档一）：跨种子并行，线程数 = {threads}（可用 `--threads N` 覆盖）");

    let gpu = gpu_from_args(&args);
    if gpu {
        if let Some(msg) = gpu_refusal::<PR>() {
            eprintln!("GPU 档（档二）拒绝：{msg}");
            std::process::exit(1);
        }
        eprintln!("# GPU 档（档二）已开：实验性（f32 不守恒、结果与 CPU 不逐 bit 相同），仅用于大规模网格性能探索");
    }
    set_gpu(gpu);

    println!("# 干净 r(m)（阈值固定 T=5.0，代谢率 m ∈ 0.05..0.45，g=0.5，指数期到 N={N_TARGET}）");
    for m in [0.05, 0.15, 0.30, 0.45] {
        let g = Genome::from_threshold_metabolic(5.0, m);
        let (mean, std, n) = measure_r_multi::<PR>(g, N_TARGET, N_SEEDS, threads);
        println!("  m={m:.2}: r={mean:.5} ± {std:.5} (n={n})");
    }

    println!("\n# 干净 r(T)（代谢率固定 m=0.15，阈值 T ∈ 2..8）");
    for t in [2.0, 5.0, 8.0] {
        let g = Genome::from_threshold_metabolic(t, 0.15);
        let (mean, std, n) = measure_r_multi::<PR>(g, N_TARGET, N_SEEDS, threads);
        println!("  T={t:.1}: r={mean:.5} ± {std:.5} (n={n})");
    }
}
