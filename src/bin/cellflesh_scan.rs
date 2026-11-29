//! 第一实验（PREREGISTRATION §6）：27 组合 × 10 种子扫描。
//!
//! 用法：
//!   cargo run --release --bin cellflesh_scan -- probe <inject> <decay> <mu> <threshold> [n_ticks]
//!   cargo run --release --bin cellflesh_scan -- scan
//!
//! 失败线：27 组合内手播谱系全部无法持久 N → 动力学被证伪 → 换参数。
//! 通过线：某组合内存在变异产生的非手播谱系，持久 ≥ 手播、占 ≥50% 活格、手播谱系活格 = 0（自然取代）。

use life::cellflesh::*;

// ---------- 确定性 RNG ----------
struct Lcg(u64);
impl Lcg {
    fn new(seed: u64) -> Self {
        Lcg(seed.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(0xD1B54A32D192ED03))
    }
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

// ---------- 27 个 const 参数化组合 ----------
macro_rules! combo {
    ($name:ident, $inject:expr, $decay:expr, $mu:expr) => {
        #[allow(non_camel_case_types)]
        pub struct $name;
        impl Params for $name {
            const GRID: usize = 64;
            const R_INJECT: f64 = $inject;
            const R_DECAY: f64 = $decay;
            const D: f64 = 1.0;
            const MU: f64 = $mu;
        }
    };
}
combo!(C_i0p1_d0p001_m0p001, 0.1, 0.001, 0.001);
combo!(C_i0p1_d0p001_m0p01, 0.1, 0.001, 0.01);
combo!(C_i0p1_d0p001_m0p1, 0.1, 0.001, 0.1);
combo!(C_i0p1_d0p01_m0p001, 0.1, 0.01, 0.001);
combo!(C_i0p1_d0p01_m0p01, 0.1, 0.01, 0.01);
combo!(C_i0p1_d0p01_m0p1, 0.1, 0.01, 0.1);
combo!(C_i0p1_d0p1_m0p001, 0.1, 0.1, 0.001);
combo!(C_i0p1_d0p1_m0p01, 0.1, 0.1, 0.01);
combo!(C_i0p1_d0p1_m0p1, 0.1, 0.1, 0.1);
combo!(C_i1p0_d0p001_m0p001, 1.0, 0.001, 0.001);
combo!(C_i1p0_d0p001_m0p01, 1.0, 0.001, 0.01);
combo!(C_i1p0_d0p001_m0p1, 1.0, 0.001, 0.1);
combo!(C_i1p0_d0p01_m0p001, 1.0, 0.01, 0.001);
combo!(C_i1p0_d0p01_m0p01, 1.0, 0.01, 0.01);
combo!(C_i1p0_d0p01_m0p1, 1.0, 0.01, 0.1);
combo!(C_i1p0_d0p1_m0p001, 1.0, 0.1, 0.001);
combo!(C_i1p0_d0p1_m0p01, 1.0, 0.1, 0.01);
combo!(C_i1p0_d0p1_m0p1, 1.0, 0.1, 0.1);
combo!(C_i10_d0p001_m0p001, 10.0, 0.001, 0.001);
combo!(C_i10_d0p001_m0p01, 10.0, 0.001, 0.01);
combo!(C_i10_d0p001_m0p1, 10.0, 0.001, 0.1);
combo!(C_i10_d0p01_m0p001, 10.0, 0.01, 0.001);
combo!(C_i10_d0p01_m0p01, 10.0, 0.01, 0.01);
combo!(C_i10_d0p01_m0p1, 10.0, 0.01, 0.1);
combo!(C_i10_d0p1_m0p001, 10.0, 0.1, 0.001);
combo!(C_i10_d0p1_m0p01, 10.0, 0.1, 0.01);
combo!(C_i10_d0p1_m0p1, 10.0, 0.1, 0.1);

// 诊断用：D<1（细胞可保留能量）的对照臂，用于验证「D=1.0 是灭绝主因」。
#[allow(non_camel_case_types)]
pub struct C_D0p1_inj10_dec0p001_m0p01;
impl Params for C_D0p1_inj10_dec0p001_m0p01 {
    const GRID: usize = 64;
    const R_INJECT: f64 = 10.0;
    const R_DECAY: f64 = 0.001;
    const D: f64 = 0.1;
    const MU: f64 = 0.01;
}
#[allow(non_camel_case_types)]
pub struct C_D0p5_inj10_dec0p001_m0p01;
impl Params for C_D0p5_inj10_dec0p001_m0p01 {
    const GRID: usize = 64;
    const R_INJECT: f64 = 10.0;
    const R_DECAY: f64 = 0.001;
    const D: f64 = 0.5;
    const MU: f64 = 0.01;
}

// 手播初始能量（最小复制体的一次性 priming，属播种参数非物理参数）。
const SEED_ENERGY: f64 = 10.0;
/// 「手播谱系」= 与 wildtype 的 Hamming 距离 ≤ HAMMING_H 的 quasispecies 簇（codex 一审 §三②）。
const HAMMING_H: u32 = 2;
/// K6 遗传性判定的最小复制事件数；低于此数 → unevaluable（不 vacuously 通过）。
const MIN_HEREDITY: u64 = 10;

/// 单个种子的一次运行结果。
#[derive(Debug, Clone)]
struct SeedOutcome {
    seed: u64,
    final_living: usize,
    final_handseeded: usize,
    final_mutant: usize,
    first_mutant_tick: Option<u64>,
    handseeded_ticks_alive: u64,
    mutant_ticks_alive: u64,
    /// K6 遗传性：None = unevaluable（复制事件 < MIN_HEREDITY）。
    heredity_rate: Option<f64>,
    /// 每血统的复制率（复制次数 / 该血统 cell-tick），用于「竞争性取代」判据。
    s_wildtype: f64,
    s_mutant: f64,
    replications: u64,
}

impl SeedOutcome {
    /// 自然取代（通过线的一条种子级判据）：突变簇竞争性取代 wildtype 簇。
    /// 关键 = s_mutant > s_wildtype（突变簇复制率更高），不是精确匹配的漂变吸收态。
    fn replaced(&self) -> bool {
        self.final_living > 0
            && self.final_handseeded == 0
            && self.first_mutant_tick.is_some()
            && self.final_mutant >= self.final_living / 2
            && self.mutant_ticks_alive >= self.handseeded_ticks_alive
            && self.s_mutant > self.s_wildtype
    }
    fn extinct(&self) -> bool {
        self.final_living == 0
    }
}

fn run_seed<P: Params>(seed: u64, handseed: Genome, n_ticks: u64, sample_every: u64, seed_at: (usize, usize)) -> (SeedOutcome, Vec<(u64, usize, usize, usize)>) {
    let mut grid = Grid::<P>::new();
    let ci = Grid::<P>::idx(seed_at.0, seed_at.1);
    grid.state[ci] = CellState::Structure;
    grid.genome[ci] = Some(handseed);
    grid.energy[ci] = SEED_ENERGY;

    let mut ledger = Ledger::default();
    ledger.wildtype = Some(handseed); // 观察参照（只测量，非选择）
    ledger.hamming_h = HAMMING_H;
    let mut rng = Lcg::new(seed);
    let mut next = || rng.next();

    let wild = handseed;
    let mut first_mutant = None;
    let mut hand_ticks = 0u64;
    let mut mutant_ticks = 0u64;
    let mut traj = Vec::new();

    for t in 0..n_ticks {
        tick_world(&mut grid, &mut ledger, &mut next);
        let (living, hand, mutant) = count_lineages::<P>(&grid, &wild);
        if mutant > 0 && first_mutant.is_none() {
            first_mutant = Some(t + 1);
        }
        if hand > 0 { hand_ticks += 1; }
        if mutant > 0 { mutant_ticks += 1; }
        if (t + 1) % sample_every == 0 {
            traj.push((t + 1, living, hand, mutant));
        }
        // 灭绝是吸收态（无自发产生），提前终止以省算力。
        if living == 0 {
            break;
        }
    }

    let rate = if ledger.heredity_total >= MIN_HEREDITY {
        Some(ledger.heredity_match as f64 / ledger.heredity_total as f64)
    } else {
        None
    };
    let s_wildtype = if hand_ticks > 0 { ledger.wildtype_repl as f64 / hand_ticks as f64 } else { 0.0 };
    let s_mutant = if mutant_ticks > 0 { ledger.mutant_repl as f64 / mutant_ticks as f64 } else { 0.0 };
    let (fl, fh, fm) = count_lineages::<P>(&grid, &wild);
    let out = SeedOutcome {
        seed,
        final_living: fl,
        final_handseeded: fh,
        final_mutant: fm,
        first_mutant_tick: first_mutant,
        handseeded_ticks_alive: hand_ticks,
        mutant_ticks_alive: mutant_ticks,
        heredity_rate: rate,
        s_wildtype,
        s_mutant,
        replications: ledger.replications,
    };
    (out, traj)
}

fn count_lineages<P: Params>(grid: &Grid<P>, wild: &Genome) -> (usize, usize, usize) {
    let mut living = 0;
    let mut hand = 0;
    let mut mutant = 0;
    for i in 0..P::GRID * P::GRID {
        if grid.state[i] == CellState::Structure {
            living += 1;
            match grid.genome[i] {
                Some(g) if hamming(&g, wild) <= HAMMING_H => hand += 1,
                Some(_) => mutant += 1,
                None => {}
            }
        }
    }
    (living, hand, mutant)
}

fn probe<P: Params>(handseed: Genome, n_ticks: u64) {
    let (out, traj) = run_seed::<P>(42, handseed, n_ticks, n_ticks / 40, (1, 1));
    let hered = out.heredity_rate.map(|r| format!("{r:.3}")).unwrap_or_else(|| "n/a".to_string());
    println!("handseed threshold = {:.3}", handseed.replicate_threshold());
    println!("final: living={} handseeded={} mutant={} heredity={} repl={} s_w={:.3} s_m={:.3}",
        out.final_living, out.final_handseeded, out.final_mutant, hered, out.replications, out.s_wildtype, out.s_mutant);
    println!("first_mutant_tick={:?} hand_ticks={} mutant_ticks={}",
        out.first_mutant_tick, out.handseeded_ticks_alive, out.mutant_ticks_alive);
    println!("tick  living  hand  mutant");
    for (t, l, h, m) in traj {
        println!("{t}  {l}  {h}  {m}");
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() >= 2 && args[1] == "probe" {
        // probe <inject> <decay> <mu> <threshold> [n_ticks]
        let inject: f64 = args[2].parse().unwrap();
        let decay: f64 = args[3].parse().unwrap();
        let mu: f64 = args[4].parse().unwrap();
        let threshold: f64 = args[5].parse().unwrap();
        let n: u64 = args.get(6).map(|s| s.parse().unwrap()).unwrap_or(20000);
        let hs = Genome::from_threshold(threshold);
        // 用宏把 (inject,decay,mu) 映射到具体 combo 类型。
        macro_rules! dispatch {
            ($([$i:literal,$d:literal,$m:literal] => $t:ty),* $(,)?) => {
                match (inject, decay, mu) {
                    $((x, y, z) if (x - $i).abs() < 1e-9 && (y - $d).abs() < 1e-9 && (z - $m).abs() < 1e-9 => probe::<$t>(hs, n),)*
                    _ => eprintln!("未知组合 {inject}/{decay}/{mu}"),
                }
            };
        }
        dispatch!(
            [0.1, 0.001, 0.001] => C_i0p1_d0p001_m0p001,
            [0.1, 0.001, 0.01] => C_i0p1_d0p001_m0p01,
            [0.1, 0.001, 0.1] => C_i0p1_d0p001_m0p1,
            [0.1, 0.01, 0.001] => C_i0p1_d0p01_m0p001,
            [0.1, 0.01, 0.01] => C_i0p1_d0p01_m0p01,
            [0.1, 0.01, 0.1] => C_i0p1_d0p01_m0p1,
            [0.1, 0.1, 0.001] => C_i0p1_d0p1_m0p001,
            [0.1, 0.1, 0.01] => C_i0p1_d0p1_m0p01,
            [0.1, 0.1, 0.1] => C_i0p1_d0p1_m0p1,
            [1.0, 0.001, 0.001] => C_i1p0_d0p001_m0p001,
            [1.0, 0.001, 0.01] => C_i1p0_d0p001_m0p01,
            [1.0, 0.001, 0.1] => C_i1p0_d0p001_m0p1,
            [1.0, 0.01, 0.001] => C_i1p0_d0p01_m0p001,
            [1.0, 0.01, 0.01] => C_i1p0_d0p01_m0p01,
            [1.0, 0.01, 0.1] => C_i1p0_d0p01_m0p1,
            [1.0, 0.1, 0.001] => C_i1p0_d0p1_m0p001,
            [1.0, 0.1, 0.01] => C_i1p0_d0p1_m0p01,
            [1.0, 0.1, 0.1] => C_i1p0_d0p1_m0p1,
            [10.0, 0.001, 0.001] => C_i10_d0p001_m0p001,
            [10.0, 0.001, 0.01] => C_i10_d0p001_m0p01,
            [10.0, 0.001, 0.1] => C_i10_d0p001_m0p1,
            [10.0, 0.01, 0.001] => C_i10_d0p01_m0p001,
            [10.0, 0.01, 0.01] => C_i10_d0p01_m0p01,
            [10.0, 0.01, 0.1] => C_i10_d0p01_m0p1,
            [10.0, 0.1, 0.001] => C_i10_d0p1_m0p001,
            [10.0, 0.1, 0.01] => C_i10_d0p1_m0p01,
            [10.0, 0.1, 0.1] => C_i10_d0p1_m0p1,
        );
        // 诊断：D=0.1 / D=0.5 对照臂。
        if (inject - 10.0).abs() < 1e-9 && (decay - 0.001).abs() < 1e-9 && (mu - 0.01).abs() < 1e-9 {
            if let Some(Ok(d)) = args.get(7).map(|s| s.parse::<f64>()) {
                match d {
                    x if (x - 0.1).abs() < 1e-9 => { probe::<C_D0p1_inj10_dec0p001_m0p01>(hs, n); return; }
                    x if (x - 0.5).abs() < 1e-9 => { probe::<C_D0p5_inj10_dec0p001_m0p01>(hs, n); return; }
                    _ => {}
                }
            }
        }
        return;
    }

    // 默认：全 27 组合扫描。种子钉死近源 (1,1)（codex 一审 §二②）。
    let handseed = Genome::from_threshold(1.0);
    let n_ticks: u64 = 100_000;
    let n_seeds: u64 = 10;
    println!("# 第一实验扫描：handseed_threshold={:.3} N={n_ticks} seeds={n_seeds} seed_at=(1,1) HAMMING_H={HAMMING_H} DENSITY_COST={DENSITY_COST}", handseed.replicate_threshold());
    println!("combo  inject decay mu  | extinct wt coexist replaced | med_living heredity | K5(a,b)");

    macro_rules! run_combo {
        ($t:ty, $label:expr) => {{
            let mut extinct = 0; let mut wt = 0; let mut co = 0; let mut rep = 0;
            let mut livings = Vec::new();
            let mut hered_sum = 0.0f64; let mut hered_n = 0u64;
            for s in 0..n_seeds {
                let (o, _) = run_seed::<$t>(s, handseed, n_ticks, n_ticks, (1, 1));
                livings.push(o.final_living);
                if let Some(r) = o.heredity_rate { hered_sum += r; hered_n += 1; }
                if o.replaced() { rep += 1; }
                else if o.extinct() { extinct += 1; }
                else if o.final_mutant == 0 { wt += 1; }
                else { co += 1; }
            }
            livings.sort();
            let med = livings[(n_seeds / 2) as usize];
            let hstr = if hered_n > 0 { format!("{:.3}", hered_sum / hered_n as f64) } else { "n/a".to_string() };
            // K5 选择压非空（双臂）：非复制者 vs wildtype 复制者，各 n_seeds 种子、N=10000。
            let (a_survived, b_survived) = k5_selection_pressure::<$t>(n_seeds, 10_000, (1, 1), &handseed, SEED_ENERGY);
            println!("{} | {extinct} {wt} {co} {rep} | {med} {hstr} | ({a_survived},{b_survived})", $label);
        }};
    }
    run_combo!(C_i0p1_d0p001_m0p001, "c01 0.1 0.001 0.001");
    run_combo!(C_i0p1_d0p001_m0p01, "c02 0.1 0.001 0.01");
    run_combo!(C_i0p1_d0p001_m0p1, "c03 0.1 0.001 0.1");
    run_combo!(C_i0p1_d0p01_m0p001, "c04 0.1 0.01 0.001");
    run_combo!(C_i0p1_d0p01_m0p01, "c05 0.1 0.01 0.01");
    run_combo!(C_i0p1_d0p01_m0p1, "c06 0.1 0.01 0.1");
    run_combo!(C_i0p1_d0p1_m0p001, "c07 0.1 0.1 0.001");
    run_combo!(C_i0p1_d0p1_m0p01, "c08 0.1 0.1 0.01");
    run_combo!(C_i0p1_d0p1_m0p1, "c09 0.1 0.1 0.1");
    run_combo!(C_i1p0_d0p001_m0p001, "c10 1.0 0.001 0.001");
    run_combo!(C_i1p0_d0p001_m0p01, "c11 1.0 0.001 0.01");
    run_combo!(C_i1p0_d0p001_m0p1, "c12 1.0 0.001 0.1");
    run_combo!(C_i1p0_d0p01_m0p001, "c13 1.0 0.01 0.001");
    run_combo!(C_i1p0_d0p01_m0p01, "c14 1.0 0.01 0.01");
    run_combo!(C_i1p0_d0p01_m0p1, "c15 1.0 0.01 0.1");
    run_combo!(C_i1p0_d0p1_m0p001, "c16 1.0 0.1 0.001");
    run_combo!(C_i1p0_d0p1_m0p01, "c17 1.0 0.1 0.01");
    run_combo!(C_i1p0_d0p1_m0p1, "c18 1.0 0.1 0.1");
    run_combo!(C_i10_d0p001_m0p001, "c19 10.0 0.001 0.001");
    run_combo!(C_i10_d0p001_m0p01, "c20 10.0 0.001 0.01");
    run_combo!(C_i10_d0p001_m0p1, "c21 10.0 0.001 0.1");
    run_combo!(C_i10_d0p01_m0p001, "c22 10.0 0.01 0.001");
    run_combo!(C_i10_d0p01_m0p01, "c23 10.0 0.01 0.01");
    run_combo!(C_i10_d0p01_m0p1, "c24 10.0 0.01 0.1");
    run_combo!(C_i10_d0p1_m0p001, "c25 10.0 0.1 0.001");
    run_combo!(C_i10_d0p1_m0p01, "c26 10.0 0.1 0.01");
    run_combo!(C_i10_d0p1_m0p1, "c27 10.0 0.1 0.1");
}
