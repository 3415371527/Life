//! L3 子目标 1 实验：尸体 niche construction（Tier1 非平稳杀线探针）。
//!
//! 扫描注入模式 × 扩散，找「尸体斑块化」（Moran's I ≥ 0.1）的参数组合。
//! 用法：cargo run --release --bin cellflesh_l3 [n_ticks]

use life::cellflesh::*;

/// 局部注入 + 局部扩散 + 腐解释放底物（净亏损 + 底物回注 → carcass hotspot 正反馈 → 尸体斑块）。
struct Local;
impl Params for Local {
    const GRID: usize = 64;
    const R_INJECT: f64 = 0.0;
    const R_DECAY: f64 = 0.005;
    const D: f64 = 0.1;
    const MU: f64 = 0.01;
    const INJECT_UNIFORM: f64 = 0.02;
    const CORPSE_DECAY: f64 = 0.005;
    const DETRITUS_RECYCLE: f64 = 1.0;
}

/// 无尸对照（局部注入同 Local，但死亡直接 Empty）。
struct LocalNo;
impl Params for LocalNo {
    const GRID: usize = 64;
    const R_INJECT: f64 = 0.0;
    const R_DECAY: f64 = 0.01;
    const D: f64 = 0.1;
    const MU: f64 = 0.01;
    const INJECT_UNIFORM: f64 = 0.05;
}

/// 全局有限池 + 半局部扩散（对照：能量均匀 → 尸体均匀）。
struct Global;
impl Params for Global {
    const GRID: usize = 64;
    const R_INJECT: f64 = 0.0;
    const R_DECAY: f64 = 0.01;
    const D: f64 = 0.5;
    const MU: f64 = 0.01;
    const INJECT_TOTAL: f64 = 40.0;
    const CORPSE_DECAY: f64 = 0.01;
}

fn run<P: Params>(seed: u64, n_ticks: u64) -> (f64, usize, usize) {
    let mut grid = Grid::<P>::new();
    let g = P::GRID;
    for z in g / 2 - 4..g / 2 + 4 {
        for x in g / 2 - 4..g / 2 + 4 {
            let i = Grid::<P>::idx(x, z);
            grid.state[i] = CellState::Type0;
            grid.genome[i] = Some(Genome::from_threshold_metabolic(0.2, 0.05));
            grid.energy[i] = 1.0;
        }
    }
    let mut ledger = Ledger::default();
    let mut rng = SplitMix64::new(seed);
    let mut next = || rng.next();
    for _ in 0..n_ticks {
        tick_world(&mut grid, &mut ledger, &mut next);
    }
    let moran = corpse_morans_i(&grid);
    let corpse = grid.state.iter().filter(|&&s| s == CellState::Corpse).count();
    let alive = living_count(&grid);
    (moran, corpse, alive)
}

fn main() {
    let n_ticks: u64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(5000);
    let (ml, cl, al) = run::<Local>(42, n_ticks);
    let (mn, cn, an) = run::<LocalNo>(42, n_ticks);
    let (mg, cg, ag) = run::<Global>(42, n_ticks);
    println!("tick={n_ticks}");
    println!("局部注入 D=0.1 有尸: Moran's I={ml:.4} corpse={cl} alive={al}");
    println!("局部注入 D=0.1 无尸: Moran's I={mn:.4} corpse={cn} alive={an}");
    println!("全局池   D=0.5 有尸: Moran's I={mg:.4} corpse={cg} alive={ag}");
}
