//! L3 子目标 2 gate2 实验：形态素图案 → 复制门控 → 分化。
//!
//! 用法：
//!   cargo run --release --bin cellflesh_gate2 -- [--pilot] [--seeds N] [--ticks T] [--steps K] [--d D]
//!
//! - 默认：跑 A 臂（门控 ON）与 B 臂（门控 OFF）各 N seed，打印每 seed 的 Δu（Type1−Type0 平均局部 u）。
//! - `--pilot`：单 seed 跑耦合场，分开打印耦合前/后场统计，用于校准 u_opt/U_WIDTH。
//! - `--d D`：形态素扩散系数（默认 10；<8.57 做无斑图对照，保持 u*=1.0）。

use life::cellflesh::*;

/// 耦合实验参数（v3 冻结）：周转 = 衰变 0.01 + 均匀注入 0.05（能量充裕）+ 代谢 0.01；
/// 能量扩散 0.1、无突变、子代能量对称分裂。选择压 = 死生替换下的差异复制（门控决定谁填空格）。
struct Coupled;
impl Params for Coupled {
    const GRID: usize = 64;
    const R_INJECT: f64 = 0.0;
    const R_DECAY: f64 = 0.01;
    const D: f64 = 0.1;
    const MU: f64 = 0.0;
    const INJECT_UNIFORM: f64 = 0.05;
    const CHILD_ENERGY_SPLIT: f64 = 0.5;
}

/// 从均匀态跑 Schnakenberg 显式 Euler dt=1e-6 固定 2e6 步（gate1 已封板）。
/// `d=10` → 成熟 Turing 斑图；`d=5`（< d_c≈8.57）→ 稳定均匀态（无斑图对照，u*=1.0 不变）。
fn form_pattern(n: usize, d: f64, seed: u64) -> MorphogenField {
    let mut field = MorphogenField::new_turing(n, 1.0, 0.9, 0.01, seed);
    let dx = 1.0 / n as f64;
    for _ in 0..2_000_000 {
        field.step(0.1, 0.9, 100.0, d, 1e-6, dx, 1.0);
    }
    field
}

/// 均匀对称播种（全网格棋盘格）：Type0 占 1/4、Type1 占 1/4、空 1/2，无中心/周边偏置（消 founder）。
fn seed_cells<P: Params>(grid: &mut Grid<P>, genome: Genome) {
    let g = P::GRID;
    for z in 0..g {
        for x in 0..g {
            if (x + z) % 2 == 0 {
                let state = if x % 2 == 0 { CellState::Type0 } else { CellState::Type1 };
                let i = Grid::<P>::idx(x, z);
                grid.state[i] = state;
                grid.genome[i] = Some(genome.clone());
                grid.energy[i] = 1.0;
            }
        }
    }
}

/// 单臂跑：形成图案 → 播种 → 耦合跑 n_ticks → 返回 (Δu, Type0 数, Type1 数)。
/// `u_opts` 决定门控（[0.75,1.25] 对称；对调 [1.25,0.75] 做方向性消融）。
fn run_arm(
    field: &MorphogenField,
    gating: bool,
    d: f64,
    seed: u64,
    n_ticks: u64,
    steps: u64,
    u_opts: [f64; 4],
) -> (f64, usize, usize) {
    let g = Genome::from_morphogen(0.15, 0.01, 0xE4, 0, u_opts);
    let genome = if gating {
        g
    } else {
        let mut ng = g;
        ng.0[4] &= !0x02; // 清门控位（其余基因逐位相同，只差门控）
        ng
    };

    let mut field = field.clone();
    let mut morpho = MORPHOGEN_DEFAULT;
    morpho.d = d;

    let mut grid = Grid::<Coupled>::new();
    seed_cells(&mut grid, genome);

    let mut ledger = Ledger::default();
    let mut rng = SplitMix64::new(seed.wrapping_add(0xABCD));
    let mut next = || rng.next();
    for _ in 0..n_ticks {
        tick_world_coupled(&mut grid, &mut field, &morpho, steps, &mut ledger, &mut next);
    }

    let du = type_u_segregation(&grid, &field);
    let n0 = grid.state.iter().filter(|&&s| s == CellState::Type0).count();
    let n1 = grid.state.iter().filter(|&&s| s == CellState::Type1).count();
    (du, n0, n1)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let pilot = args.iter().any(|a| a == "--pilot");
    let seeds: u64 = args
        .iter()
        .position(|a| a == "--seeds")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(5);
    let ticks: u64 = args
        .iter()
        .position(|a| a == "--ticks")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(2000);
    let steps: u64 = args
        .iter()
        .position(|a| a == "--steps")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(100);
    let d: f64 = args
        .iter()
        .position(|a| a == "--d")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(10.0);

    if pilot {
        // 分开打印耦合前（纯场 2e6 步）与耦合后（细胞分泌后）的场统计。
        let field = form_pattern(Coupled::GRID, d, 0);
        let mn_pre = field.u.iter().cloned().fold(f64::INFINITY, f64::min);
        let mx_pre = field.u.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let mean_pre = field.u.iter().sum::<f64>() / field.u.len() as f64;
        let (du, n0, n1) = run_arm(&field, false, d, 0, ticks, steps, [-0.25, 0.25, 0.0, 0.0]);
        println!("pilot d={d} ticks={ticks} steps={steps}");
        println!("  耦合前(纯场): min={mn_pre:.4} max={mx_pre:.4} mean={mean_pre:.4} range={:.4}", mx_pre - mn_pre);
        println!("  B门控OFF: Δu={du:.4}  Type0={n0}  Type1={n1}");
        return;
    }

    println!("gate2 d={d} ticks={ticks} steps={steps} seeds={seeds}");
    let mut a_min = f64::INFINITY;
    let mut b_max = f64::NEG_INFINITY;
    for s in 0..seeds {
        let field = form_pattern(Coupled::GRID, d, s);
        let (du_a, n0a, n1a) = run_arm(&field, true, d, s, ticks, steps, [-0.25, 0.25, 0.0, 0.0]);
        let (du_b, _, _) = run_arm(&field, false, d, s, ticks, steps, [-0.25, 0.25, 0.0, 0.0]);
        println!(
            "  seed {s}: A(gating ON)  Δu={du_a:+.4} (T0={n0a},T1={n1a}) | B(gating OFF) Δu={du_b:+.4}"
        );
        a_min = a_min.min(du_a);
        b_max = b_max.max(du_b);
    }
    println!("  A min Δu = {a_min:+.4} | B max Δu = {b_max:+.4} | separation = {}", a_min > b_max);
}
