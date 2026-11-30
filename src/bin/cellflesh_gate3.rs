//! L3 子目标 2 gate3 pilot：分化涌现 + 专才更适（校准 + 首探）。
//!
//! 用法：`cargo run --release --bin cellflesh_gate3 -- [--seeds N] [--ticks T] [--mu M] [--d D]`
//!
//! 单臂：预成 Turing 斑图 → 均匀同质通才（u_opt=0）播种 → 共演化（μ>0 只漂 byte8）→
//! 每隔 `report_every` tick 打印：u_opt 直方图、符号 Moran's I、Δu（空间分离）、
//! 专才占比、实现态 per-u_opt 复制率。用于回填 v5 预注册的数值常数 + 首探机制是否成立。

use life::cellflesh::*;

/// gate3 主臂参数：周转 + 均匀注入（纯能量）+ 子代对称分裂 + μ>0 只漂 byte8。
struct Gate3;
impl Params for Gate3 {
    const GRID: usize = 64;
    const R_INJECT: f64 = 0.0;
    const R_DECAY: f64 = 0.01;
    const D: f64 = 0.1;
    const MU: f64 = 0.01;
    const INJECT_UNIFORM: f64 = 0.05;
    const CHILD_ENERGY_SPLIT: f64 = 0.5;
    const MUTABLE_MASK: [u8; 16] = {
        let mut m = [0u8; 16];
        m[8] = 0xFF; // u_opt[0] 可变
        m[12] = 0xFF; // s_gene（分泌符号）可变
        m
    };
}

/// 从均匀态跑 Schnakenberg 显式 Euler 成 Turing 斑图。`gamma` 可扫（换法 2 候选 C）。
/// `pattern_steps` 默认 2e6（gate1 冻结）；高 γ 需更长才成熟（γ=500 在 2e6 未成熟）。
fn form_pattern(n: usize, gamma: f64, d: f64, seed: u64, pattern_steps: u64) -> MorphogenField {
    let mut field = MorphogenField::new_turing(n, 1.0, 0.9, 0.01, seed);
    let dx = 1.0 / n as f64;
    for _ in 0..pattern_steps {
        field.step(0.1, 0.9, gamma, d, 1e-6, dx, 1.0);
    }
    field
}

/// 均匀同质播种：Type0 1/2 + 空 1/2，单基因组（通才 u_opt=0，恒等分化，门控 ON）。
fn seed_homogeneous<P: Params>(grid: &mut Grid<P>, genome: &Genome) {
    let g = P::GRID;
    for z in 0..g {
        for x in 0..g {
            if (x + z) % 2 == 0 {
                let i = Grid::<P>::idx(x, z);
                grid.state[i] = CellState::Type0;
                grid.genome[i] = Some(genome.clone());
                grid.energy[i] = 1.0;
            }
        }
    }
}

/// K-G3-3 受控入侵播种：均匀混播通才（u_opt=0）+ gap 专才（u_opt=spec），各 1/4，总 1/2，交错无偏。
/// `sgene` = 分泌符号基因值。
fn seed_mixed<P: Params>(grid: &mut Grid<P>, spec: f64, sgene: f64) {
    let mut generalist = Genome::from_morphogen(0.15, 0.01, 0xE4, 0, [0.0, 0.0, 0.0, 0.0]);
    let mut specialist = Genome::from_morphogen(0.15, 0.01, 0xE4, 0, [spec, 0.0, 0.0, 0.0]);
    let b = ((sgene.clamp(-1.0, 1.0) + 1.0) / 2.0 * 255.0).round() as u8;
    generalist.0[12] = b;
    specialist.0[12] = b;
    let g = P::GRID;
    for z in 0..g {
        for x in 0..g {
            if (x + z) % 2 == 0 {
                let i = Grid::<P>::idx(x, z);
                grid.state[i] = CellState::Type0;
                // 交错：x 偶 → 通才，x 奇 → 专才（无空间偏置，各 1/4）。
                grid.genome[i] = Some(if x % 2 == 0 { generalist.clone() } else { specialist.clone() });
                grid.energy[i] = 1.0;
            }
        }
    }
}

/// 双侧混播（强分化稳定性测试）：通才(u_opt=0) + 正专才(u_opt=+spec) + 负专才(u_opt=−spec) 各 1/3。
/// `sgene` = 分泌符号基因值（byte12，默认 0 中性）。
fn seed_bilateral<P: Params>(grid: &mut Grid<P>, spec: f64, sgene: f64) {
    let mut generalist = Genome::from_morphogen(0.15, 0.01, 0xE4, 0, [0.0, 0.0, 0.0, 0.0]);
    let mut pos = Genome::from_morphogen(0.15, 0.01, 0xE4, 0, [spec, 0.0, 0.0, 0.0]);
    let mut neg = Genome::from_morphogen(0.15, 0.01, 0xE4, 0, [-spec, 0.0, 0.0, 0.0]);
    let b = ((sgene.clamp(-1.0, 1.0) + 1.0) / 2.0 * 255.0).round() as u8;
    generalist.0[12] = b;
    pos.0[12] = b;
    neg.0[12] = b;
    let g = P::GRID;
    for z in 0..g {
        for x in 0..g {
            if (x + z) % 2 == 0 {
                let i = Grid::<P>::idx(x, z);
                grid.state[i] = CellState::Type0;
                grid.genome[i] = Some(match x % 3 {
                    0 => generalist.clone(),
                    1 => pos.clone(),
                    _ => neg.clone(),
                });
                grid.energy[i] = 1.0;
            }
        }
    }
}

/// 单符号播种（codex 复审3：拆 aligned/anti 子群，去臂级混淆）：通才(u_opt=0) + 单一正专才(u_opt=+spec)，
/// 各 1/2，交错无偏。无负专才 → 「aligned(s_gene=+1)」对 +spec 专才无歧义（= 强化自身 niche）。
fn seed_single<P: Params>(grid: &mut Grid<P>, spec: f64, sgene: f64) {
    let mut generalist = Genome::from_morphogen(0.15, 0.01, 0xE4, 0, [0.0, 0.0, 0.0, 0.0]);
    let mut specialist = Genome::from_morphogen(0.15, 0.01, 0xE4, 0, [spec, 0.0, 0.0, 0.0]);
    let b = ((sgene.clamp(-1.0, 1.0) + 1.0) / 2.0 * 255.0).round() as u8;
    generalist.0[12] = b;
    specialist.0[12] = b;
    let g = P::GRID;
    for z in 0..g {
        for x in 0..g {
            if (x + z) % 2 == 0 {
                let i = Grid::<P>::idx(x, z);
                grid.state[i] = CellState::Type0;
                grid.genome[i] = Some(if x % 2 == 0 { generalist.clone() } else { specialist.clone() });
                grid.energy[i] = 1.0;
            }
        }
    }
}

/// 活细胞 u_opt 均值（只读 Type0 的 u_opt[0]，gate3 单类型）。
fn mean_uopt<P: Params>(grid: &Grid<P>) -> f64 {
    let (mut s, mut n) = (0.0, 0usize);
    for i in 0..P::GRID * P::GRID {
        if grid.state[i].is_alive() {
            if let Some(gene) = &grid.genome[i] {
                s += gene.u_opt(0);
                n += 1;
            }
        }
    }
    if n == 0 { 0.0 } else { s / n as f64 }
}

/// 分泌符号基因 s_gene 的活细胞均值。
fn mean_sgene<P: Params>(grid: &Grid<P>) -> f64 {
    let (mut s, mut n) = (0.0, 0usize);
    for i in 0..P::GRID * P::GRID {
        if grid.state[i].is_alive() {
            if let Some(gene) = &grid.genome[i] {
                s += gene.s_gene();
                n += 1;
            }
        }
    }
    if n == 0 { 0.0 } else { s / n as f64 }
}

/// 强专才（|u_opt|>0.15）子群的 s_gene 均值。
fn mean_sgene_strong<P: Params>(grid: &Grid<P>) -> f64 {
    let (mut s, mut n) = (0.0, 0usize);
    for i in 0..P::GRID * P::GRID {
        if grid.state[i].is_alive() {
            if let Some(gene) = &grid.genome[i] {
                if gene.u_opt(0).abs() > 0.15 {
                    s += gene.s_gene();
                    n += 1;
                }
            }
        }
    }
    if n == 0 { 0.0 } else { s / n as f64 }
}

/// 分泌符号基因 |s_gene| 的活细胞均值（测中性漂移扩散：>0 表示 s_gene 已从 0 漂开）。
fn mean_abs_sgene<P: Params>(grid: &Grid<P>) -> f64 {
    let (mut s, mut n) = (0.0, 0usize);
    for i in 0..P::GRID * P::GRID {
        if grid.state[i].is_alive() {
            if let Some(gene) = &grid.genome[i] {
                s += gene.s_gene().abs();
                n += 1;
            }
        }
    }
    if n == 0 { 0.0 } else { s / n as f64 }
}

/// 专才占比：|u_opt| > 0.1 的活细胞比例。
fn specialist_frac<P: Params>(grid: &Grid<P>) -> f64 {
    let (mut spec, mut tot) = (0usize, 0usize);
    for i in 0..P::GRID * P::GRID {
        if grid.state[i].is_alive() {
            if let Some(gene) = &grid.genome[i] {
                tot += 1;
                if gene.u_opt(0).abs() > 0.1 {
                    spec += 1;
                }
            }
        }
    }
    if tot == 0 { 0.0 } else { spec as f64 / tot as f64 }
}

/// 中位数。
fn median(v: &[f64]) -> f64 {
    let mut s: Vec<f64> = v.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = s.len();
    if n == 0 {
        0.0
    } else if n % 2 == 1 {
        s[n / 2]
    } else {
        (s[n / 2 - 1] + s[n / 2]) / 2.0
    }
}

/// 配对置换检验（单侧 H1: 差值中位 > 0）。对每个置换随机翻转符号，比较均值。
fn permutation_paired(diffs: &[f64], n_perm: usize, seed: u64) -> f64 {
    let n = diffs.len();
    if n == 0 {
        return 1.0;
    }
    let observed = diffs.iter().sum::<f64>() / n as f64;
    let mut rng = SplitMix64::new(seed);
    let mut next = || rng.next();
    let mut ge = 0usize;
    for _ in 0..n_perm {
        let mut s = 0.0;
        for &d in diffs {
            s += if next() < 0.5 { d } else { -d };
        }
        if s / n as f64 >= observed {
            ge += 1;
        }
    }
    (ge + 1) as f64 / (n_perm + 1) as f64
}

/// 单臂入侵（共演化）：返回 `(Δf, 末态活格数, 总复制数, 专才 per-capita 复制率)`。
/// Δf = f_spec(T) − f_spec(0)（专才频率变化，竞争口径）。μ=0 由调用方保证。
/// 末态活格数/总复制数是「绝对 fitness」口径。`r_spec` = 专才复制数 /（专才平均格数 × ticks）。
/// `single=true` 用单符号播种（拆 aligned/anti 子群），`r_spec` 按 byte8 精确分群（16 箱太粗）。
/// `field` 传入预成场（克隆后推进，省掉重复 form_pattern）。
fn run_invasion_arm(
    seed: u64,
    spec: f64,
    d: f64,
    gamma: f64,
    ticks: u64,
    inv_steps: u64,
    active: f64,
    sgene: f64,
    secretion_rate: f64,
    field: &MorphogenField,
    single: bool,
) -> (f64, usize, u64, f64) {
    set_active_coupling(active);
    set_secretion_rate(secretion_rate);
    let mut field = field.clone();
    let mut morpho = MORPHOGEN_DEFAULT;
    morpho.d = d;
    morpho.gamma = gamma;
    let mut grid = Grid::<Gate3>::new();
    let spec_byte = ((spec.clamp(U_OPT_MIN, U_OPT_MAX) - U_OPT_MIN) / (U_OPT_MAX - U_OPT_MIN) * 255.0).round() as u8;
    if single {
        seed_single(&mut grid, spec, sgene);
    } else {
        seed_bilateral(&mut grid, spec, sgene);
    }
    let mut ledger = Ledger::default();
    let mut rng = SplitMix64::new(seed.wrapping_add(0xABCD));
    let mut next = || rng.next();
    let f0 = specialist_frac(&grid);
    let spec0 = count_byte8::<Gate3>(&grid, spec_byte) as f64;
    for _ in 0..ticks {
        tick_world_coupled(&mut grid, &mut field, &morpho, inv_steps, &mut ledger, &mut next);
    }
    let ft = specialist_frac(&grid);
    let alive_t = living_count(&grid);
    let spec_t = count_byte8::<Gate3>(&grid, spec_byte) as f64;
    let repl_spec = ledger.repl_by_byte8[spec_byte as usize] as f64;
    let r_spec = repl_spec / (((spec0 + spec_t) / 2.0) * ticks as f64).max(1.0);
    (ft - f0, alive_t, ledger.replications, r_spec)
}

/// 计数：活细胞中 genome.0[8]（u_opt[0] 编码字节）== `byte` 的格数（精确分群，非 16 箱）。
fn count_byte8<P: Params>(grid: &Grid<P>, byte: u8) -> usize {
    let mut n = 0;
    for i in 0..P::GRID * P::GRID {
        if grid.state[i].is_alive() {
            if let Some(gene) = &grid.genome[i] {
                if gene.0[8] == byte {
                    n += 1;
                }
            }
        }
    }
    n
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let get = |k: &str, d: f64| -> f64 {
        args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).and_then(|s| s.parse().ok()).unwrap_or(d)
    };
    let seeds = get("--seeds", 5.0) as u64;
    let ticks = get("--ticks", 20000.0) as u64;
    let mu = get("--mu", 0.01);
    let d = get("--d", 10.0);
    let gamma = get("--gamma", 100.0);
    let steps = get("--steps", 100.0) as u64;
    let pattern_steps = get("--pattern-steps", 2_000_000.0) as u64;
    let seed_offset = get("--seed-offset", 0.0) as u64;
    let report_every = get("--report-every", 1000.0) as u64;
    set_mutation_rate(Some(mu)); // 让 --mu 真正生效（修 codex v8 点 5②：此前 --mu 是死参数）
    set_density_cost(get("--density-cost", 0.0)); // 换法 2 候选 E：密度依赖加强
    set_secretion_rate(get("--secretion-rate", 0.02)); // 换法 2：隔离密度-场耦合（0=静态场）
    set_uopt_mutation(get("--uopt-step", 0.0) as u8, get("--uopt-mu", 0.0)); // 对称突变核（0=bit翻转）
    set_active_coupling(get("--active", 0.0)); // 类型依赖分泌（保护者对抗自毁，0=对称）

    println!("gate3 pilot seeds={seeds} ticks={ticks} mu={mu} d={d} steps={steps} seed_offset={seed_offset} report_every={report_every}");

    // K-G3-3 受控入侵：μ=0 混播，测专才频率变化。`--invasion-steps` 控制共演化（0=冻结场，>0=共演化）。
    // `--bilateral` 用双侧播种（通才+正专才+负专才各 1/3，强分化稳定性测试）。
    if args.iter().any(|a| a == "--invasion") {
        let spec = get("--spec", -0.2);
        let iticks = get("--ticks", 2000.0) as u64;
        let id = get("--d", 10.0);
        let inv_steps = get("--invasion-steps", 0.0) as u64;
        let bilateral = args.iter().any(|a| a == "--bilateral");
        println!("K-G3-3 入侵 spec={spec} ticks={iticks} d={id} steps={inv_steps} bilateral={bilateral} seeds={seeds}");
        set_mutation_enabled(false); // μ=0 受控（修 codex v8 点 5①：此前未冻结突变，Δf 被 μ=0.01 污染）
        for s in 0..seeds {
            let mut field = form_pattern(Gate3::GRID, gamma, id, s + seed_offset, pattern_steps);
            let mut morpho = MORPHOGEN_DEFAULT;
            morpho.d = id;
            morpho.gamma = gamma;
            let mut grid = Grid::<Gate3>::new();
            let sgene = get("--sgene", 1.0);
            if bilateral {
                seed_bilateral(&mut grid, spec, sgene);
            } else {
                seed_mixed(&mut grid, spec, sgene);
            }
            let mut ledger = Ledger::default();
            let mut rng = SplitMix64::new((s + seed_offset).wrapping_add(0xABCD));
            let mut next = || rng.next();
            let f0 = specialist_frac(&grid);
            for _ in 0..iticks {
                tick_world_coupled(&mut grid, &mut field, &morpho, inv_steps, &mut ledger, &mut next);
            }
            let ft = specialist_frac(&grid);
            println!("  seed {s}: f_spec {f0:.3} → {ft:.3}  Δf={:+.3}", ft - f0);
        }
        set_mutation_enabled(true);
        return;
    }

    // 正式模式（收口）：三臂（aligned/zero/anti-aligned）+ 配对置换检验，held-out seed。
    if args.iter().any(|a| a == "--formal") {
        let spec = get("--spec", 0.3);
        let iticks = get("--ticks", 2000.0) as u64;
        let inv_steps = get("--invasion-steps", 100.0) as u64;
        let n_perm = get("--nperm", 10000.0) as usize;
        let sr = get("--secretion-rate", 0.02);
        let single = args.iter().any(|a| a == "--single");
        println!("formal: gamma={gamma} d={d} spec={spec} ticks={iticks} seeds={seeds} offset={seed_offset} nperm={n_perm} single={single}");
        set_mutation_enabled(false);
        let mut aligned = Vec::new();
        let mut zero = Vec::new();
        let mut anti = Vec::new();
        let mut alive_a = Vec::new();
        let mut repl_a = Vec::new();
        let mut rs_a = Vec::new();
        let mut alive_z = Vec::new();
        let mut repl_z = Vec::new();
        let mut rs_z = Vec::new();
        let mut alive_n = Vec::new();
        let mut repl_n = Vec::new();
        let mut rs_n = Vec::new();
        for s in 0..seeds {
            let sid = s + seed_offset;
            let field = form_pattern(Gate3::GRID, gamma, d, sid, pattern_steps);
            let (da, la, ra, rsa) = run_invasion_arm(sid, spec, d, gamma, iticks, inv_steps, 0.1, 1.0, sr, &field, single);
            let (dz, lz, rz, rsz) = run_invasion_arm(sid, spec, d, gamma, iticks, inv_steps, 0.1, 0.0, sr, &field, single);
            let (dn, ln, rn, rsn) = run_invasion_arm(sid, spec, d, gamma, iticks, inv_steps, 0.1, -1.0, sr, &field, single);
            aligned.push(da);
            zero.push(dz);
            anti.push(dn);
            alive_a.push(la);
            repl_a.push(ra);
            rs_a.push(rsa);
            alive_z.push(lz);
            repl_z.push(rz);
            rs_z.push(rsz);
            alive_n.push(ln);
            repl_n.push(rn);
            rs_n.push(rsn);
            println!("  seed {sid}: aligned={da:+.3}(alive={la},rspec={rsa:.4}) zero={dz:+.3}(alive={lz},rspec={rsz:.4}) anti={dn:+.3}(alive={ln},rspec={rsn:.4})");
        }
        let d_az: Vec<f64> = aligned.iter().zip(&zero).map(|(a, z)| a - z).collect();
        let d_aa: Vec<f64> = aligned.iter().zip(&anti).map(|(a, n)| a - n).collect();
        let med = |v: &Vec<f64>| median(v);
        let med_usize = |v: &Vec<usize>| -> f64 { median(&v.iter().map(|&x| x as f64).collect::<Vec<f64>>()) };
        let med_u64 = |v: &Vec<u64>| -> f64 { median(&v.iter().map(|&x| x as f64).collect::<Vec<f64>>()) };
        println!("  aligned: median Δf={:+.3}  median alive={}  median repl={}  median rspec={:.4}", med(&aligned), med_usize(&alive_a), med_u64(&repl_a), med(&rs_a));
        println!("  zero:    median Δf={:+.3}  median alive={}  median repl={}  median rspec={:.4}", med(&zero), med_usize(&alive_z), med_u64(&repl_z), med(&rs_z));
        println!("  anti:    median Δf={:+.3}  median alive={}  median repl={}  median rspec={:.4}", med(&anti), med_usize(&alive_n), med_u64(&repl_n), med(&rs_n));
        println!("  paired aligned−zero: median={:+.3} 单侧置换 p={:.4}", med(&d_az), permutation_paired(&d_az, n_perm, 42));
        println!("  paired aligned−anti: median={:+.3} 单侧置换 p={:.4}", med(&d_aa), permutation_paired(&d_aa, n_perm, 43));
        set_mutation_enabled(true);
        return;
    }

    // 几何 fitness 景观 f(u_opt) = 可复制面积占比（冻结场）。
    if args.iter().any(|a| a == "--landscape") {
        println!("K-G3-1 几何 fitness 景观 f(u_opt)（冻结场 d={d} seeds={seeds}）");
        for s in 0..seeds {
            let field = form_pattern(Gate3::GRID, gamma, d, s + seed_offset, pattern_steps);
            let u_mean = field.u.iter().sum::<f64>() / field.u.len() as f64;
            let n = field.u.len();
            let mut best = (f64::NEG_INFINITY, 0.0);
            for k in 0..=20 {
                let u_opt = U_OPT_MIN + (k as f64 / 20.0) * (U_OPT_MAX - U_OPT_MIN);
                let frac = field.u.iter().filter(|&&u| (u - u_mean - u_opt).abs() <= 0.25).count() as f64 / n as f64;
                if frac > best.0 {
                    best = (frac, u_opt);
                }
            }
            println!("  seed {s}: argmax f 在 u_opt={:+.3} f={:.3}", best.1, best.0);
            for k in [0, 4, 8, 10, 12, 16, 20] {
                let u_opt = U_OPT_MIN + (k as f64 / 20.0) * (U_OPT_MAX - U_OPT_MIN);
                let frac = field.u.iter().filter(|&&u| (u - u_mean - u_opt).abs() <= 0.25).count() as f64 / n as f64;
                println!("      u_opt={:+.3}: f={:.3}", u_opt, frac);
            }
        }
        return;
    }

    // K-G3-5 冻结臂：T1 共演化 → 介入（freeze-μ 或 freeze-field）→ T2 测 match_frac 是否仍漂。
    if let Some(pos) = args.iter().position(|a| a == "--freeze") {
        let arm = args.get(pos + 1).map(|s| s.as_str()).unwrap_or("mu");
        let t1 = get("--t1", 10000.0) as u64;
        let t2 = get("--t2", 5000.0) as u64;
        println!("K-G3-5 freeze arm={arm} T1={t1} T2={t2} seeds={seeds}");
        for s in 0..seeds {
            let mut field = form_pattern(Gate3::GRID, gamma, d, s + seed_offset, pattern_steps);
            let mut morpho = MORPHOGEN_DEFAULT;
            morpho.d = d;
            morpho.gamma = gamma;
            let mut grid = Grid::<Gate3>::new();
            seed_homogeneous(&mut grid, &Genome::from_morphogen(0.15, 0.01, 0xE4, 0, [0.0; 4]));
            let mut ledger = Ledger::default();
            let mut rng = SplitMix64::new((s + seed_offset).wrapping_add(0xABCD));
            let mut next = || rng.next();
            for _ in 0..t1 {
                tick_world_coupled(&mut grid, &mut field, &morpho, steps, &mut ledger, &mut next);
            }
            let mf1 = uopt_match_frac(&grid, &field);
            if arm == "mu" {
                set_mutation_enabled(false); // 冻结突变
            }
            let freeze_steps = if arm == "field" { 0 } else { steps }; // freeze-field：停推进场
            let mut mfs = Vec::new();
            for t in 0..t2 {
                tick_world_coupled(&mut grid, &mut field, &morpho, freeze_steps, &mut ledger, &mut next);
                if (t + 1) % 1000 == 0 {
                    mfs.push(uopt_match_frac(&grid, &field));
                }
            }
            set_mutation_enabled(true); // 复位
            println!("  seed {s}: match_frac T1={mf1:.3} T2={:?}", mfs.iter().map(|v| format!("{v:.3}")).collect::<Vec<_>>());
        }
        return;
    }

    for s in 0..seeds {
        let field = form_pattern(Gate3::GRID, gamma, d, s + seed_offset, pattern_steps);
        // 场统计（锚定阈值）：u_local 的 SD/range。
        let u_mean = field.u.iter().sum::<f64>() / field.u.len() as f64;
        let var = field.u.iter().map(|u| (u - u_mean) * (u - u_mean)).sum::<f64>() / field.u.len() as f64;
        let u_min = field.u.iter().cloned().fold(f64::INFINITY, f64::min);
        let u_max = field.u.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        println!("  seed {s} 场: u∈[{u_min:.3},{u_max:.3}] mean={u_mean:.3} SD={:.3} range={:.3}", var.sqrt(), u_max - u_min);

        let mut genome = Genome::from_morphogen(0.15, 0.01, 0xE4, 0, [0.0, 0.0, 0.0, 0.0]);
        genome.0[12] = 128; // s_gene = 0 中性（分泌符号基因化初始）
        let mut morpho = MORPHOGEN_DEFAULT;
        morpho.d = d;
        morpho.gamma = gamma;
        let mut field = field.clone();
        let mut grid = Grid::<Gate3>::new();
        if args.iter().any(|a| a == "--seed-bilateral") {
            // 正对照②：播种强分化 ±0.3 + s_gene=0，看 s_gene 是否在 μ>0 下被选到 +1。
            seed_bilateral(&mut grid, 0.3, 0.0);
        } else {
            seed_homogeneous(&mut grid, &genome);
        }
        let mut ledger = Ledger::default();
        let mut rng = SplitMix64::new((s + seed_offset).wrapping_add(0xABCD));
        let mut next = || rng.next();

        for t in 0..ticks {
            tick_world_coupled(&mut grid, &mut field, &morpho, steps, &mut ledger, &mut next);
            if (t + 1) % report_every == 0 {
                let hist = uopt_histogram(&grid);
                let moran = uopt_sign_morans_i(&grid);
                let mf = uopt_match_frac(&grid, &field);
                let mean_u = mean_uopt(&grid);
                let spec = specialist_frac(&grid);
                let alive = living_count(&grid);
                let ms = mean_sgene(&grid);
                let mss = mean_sgene_strong(&grid);
                let mas = mean_abs_sgene(&grid);
                println!(
                    "    t={t:5} alive={alive:5} mean_uopt={mean_u:+.4} sgene={ms:+.3} |sgene|={mas:+.3} sgene_strong={mss:+.3} spec_frac={spec:.3} signMoran={moran:+.3} matchFrac={mf:.3} hist={hist:?}"
                );
            }
        }
        // 最终 per-u_opt 复制率：repl_by_uopt / 该箱活格数。
        let hist = uopt_histogram(&grid);
        let heredity = if ledger.heredity_total > 0 {
            ledger.heredity_match as f64 / ledger.heredity_total as f64
        } else {
            1.0
        };
        println!("    seed {s} 末态 heredity={heredity:.4} (match={}/total={})", ledger.heredity_match, ledger.heredity_total);
        println!("    seed {s} 末态 repl_by_uopt={:?}", ledger.repl_by_uopt);
        println!("    seed {s} 末态 uopt_hist={:?}", hist);
        let mut r: Vec<(usize, f64)> = (0..16).filter(|&b| hist[b] > 0)
            .map(|b| (b, ledger.repl_by_uopt[b] as f64 / hist[b] as f64)).collect();
        r.sort_by_key(|&(b, _)| b);
        for (b, rate) in &r {
            let u_opt = U_OPT_MIN + ((*b as f64) + 0.5) / 16.0 * (U_OPT_MAX - U_OPT_MIN);
            println!("      bin {b:2} u_opt≈{u_opt:+.3}: per-cell repl={rate:.4} (count={})", hist[*b]);
        }
    }
}
