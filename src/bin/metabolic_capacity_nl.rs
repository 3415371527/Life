//! ③b 开机非线性容量化验 (v2)。
//!
//! 承接 v1 (`metabolic_capacity_hd.rs`) 的负结果与 codex 修正：
//!   - v1 输入 uniform[0.2,0.8]，其「非线性未开机」的说法不完整：
//!     资源在死亡格点持续累积，新细胞出生时 r≫2，消费饱和在 v1 里其实
//!     以「出生爆发」形式开着（探针实测 base=0.5 时 sat_frac≈2.6%）。
//!   - 本轮用「基流 + 稀疏瞬态脉冲」把饱和/阈值剂量式打开：
//!     R_t = base + amp * s_t, s_t∈{0,1}, P(s=1)=p。
//!     固定 base=0.5, p=0.1，扫 amp∈{1,3,5,8}（同一 s 序列，只改振幅）。
//!
//! 任务（全部只依赖输入历史 s 或 u，不直接喂给组织）：
//!   1. MC_total：线性读出重建 s(t-k), k=0..24（记忆容量）。
//!   2. product23：纯非线性目标 (s(t-2)-μ)(s(t-3)-μ)——快脉冲对；线性天花板=0。
//!   3. product37：v1 连续性 (s(t-3)-μ)(s(t-7)-μ)。
//!   4. NARMA-10：u(t)=0.5 s(t)，标准非线性记忆任务。
//!
//! 读出器：summary3 / spatial512(原始) / spatial PCA-3,10,50,128 /
//!         linear_reservoir(512 异质 γ，纯线性零模型) / input_taps(25，线性天花板) /
//!         ESN(可选，tanh 512，通用非线性参照，非杀线)。
//!
//! 跑法：
//!   cargo run --release --bin metabolic_capacity_nl -- --mode pulse --base 0.5 --amp 5 --p 0.1 --seed 7
//!   cargo run --release --bin metabolic_capacity_nl -- --mode uniform --seed 7

#[derive(Clone, Copy)]
struct SplitMix64(u64);
impl SplitMix64 {
    fn new(seed: u64) -> Self { SplitMix64(seed.wrapping_add(0x9E3779B97F4A7C15)) }
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z = z ^ (z >> 31);
        (z >> 11) as f64 / (1u64 << 53) as f64
    }
}

const GRID: usize = 64;
const N: usize = GRID * GRID;
const DS: usize = 16;
const FDIM: usize = DS * DS * 2;

#[derive(Clone, Copy)]
struct Cell { has_r1: bool, has_r2: bool, alive: bool }

struct World {
    r: Vec<f64>, p1: Vec<f64>, p2: Vec<f64>, cells: Vec<Cell>, rng: SplitMix64,
    nocap: bool, cap: f64,
    pub sat_events: u64, pub copy_events: u64,
}

fn diffuse(f: &mut [f64], diff: f64) {
    let old = f.to_vec();
    let g = GRID as isize;
    for z in 0..GRID { for x in 0..GRID {
        let i = z * GRID + x;
        let (xi, zi) = (x as isize, z as isize);
        let mut s = old[i];
        for (dx, dz) in [(-1isize,0),(1,0),(0,-1),(0,1)] {
            let nx = (((xi+dx)%g+g)%g) as usize; let nz = (((zi+dz)%g+g)%g) as usize;
            s += old[nz*GRID+nx];
        }
        f[i] = old[i]*(1.0-diff) + (s/5.0)*diff;
    }}
}

impl World {
    fn new(seed: u64, nocap: bool, cap: f64) -> World {
        let mut w = World {
            r: vec![0.0; N], p1: vec![0.0; N], p2: vec![0.0; N],
            cells: vec![Cell { has_r1: true, has_r2: true, alive: false }; N],
            rng: SplitMix64::new(seed), nocap, cap, sat_events: 0, copy_events: 0,
        };
        for z in 0..GRID { for x in 0..GRID {
            if (x+z)%2==0 { w.cells[z*GRID+x].alive = true; w.p1[z*GRID+x] = 3.0; w.p2[z*GRID+x] = 3.0; }
        }}
        w
    }
    fn alive(&self) -> usize { self.cells.iter().filter(|c| c.alive).count() }
    fn tick(&mut self, r_t: f64) {
        let mut rng = self.rng;
        for i in 0..N { self.r[i] += r_t; }
        for i in 0..N {
            if !self.cells[i].alive { continue; }
            let c = self.cells[i];
            if !c.has_r1 && !c.has_r2 { self.cells[i].alive = false; continue; }
            if !self.nocap && self.r[i] > self.cap { self.sat_events += 1; }
            let u = if self.nocap { self.r[i] } else { self.r[i].min(self.cap) };
            self.r[i] -= u;
            match (c.has_r1, c.has_r2) {
                (true, true) => { self.p1[i] += u*0.5; self.p2[i] += u*0.5; }
                (true, false) => { self.p1[i] += u; }
                (false, true) => { self.p2[i] += u; }
                (false, false) => {}
            }
        }
        diffuse(&mut self.p1, 0.05);
        diffuse(&mut self.p2, 0.05);
        for z in 0..GRID { for x in 0..GRID {
            let i = z*GRID+x;
            if !self.cells[i].alive { continue; }
            if self.p1[i] >= 3.0 && self.p2[i] >= 3.0 {
                let g = GRID as isize; let (xi,zi)=(x as isize,z as isize);
                let mut tgt = None;
                for (dx,dz) in [(-1isize,0),(1,0),(0,-1),(0,1)] {
                    let nx=(((xi+dx)%g+g)%g) as usize; let nz=(((zi+dz)%g+g)%g) as usize;
                    if !self.cells[nz*GRID+nx].alive { tgt=Some(nz*GRID+nx); break; }
                }
                if let Some(j)=tgt {
                    self.p1[i]-=3.0; self.p2[i]-=3.0;
                    self.copy_events += 1;
                    let (mut r1,mut r2)=(self.cells[i].has_r1,self.cells[i].has_r2);
                    if rng.next()<0.005 { if rng.next()<0.5 { r1=!r1; } else { r2=!r2; } }
                    self.cells[j]=Cell{has_r1:r1,has_r2:r2,alive:true};
                }
            }
        }}
        for i in 0..N { if self.cells[i].alive && rng.next()<0.05 { self.cells[i].alive=false; } }
        for i in 0..N { self.p1[i]*=0.95; self.p2[i]*=0.95; }
        self.rng = rng;
    }
    fn spatial_state(&self) -> Vec<f64> {
        let mut out = vec![0.0f64; FDIM];
        let block = GRID / DS;
        for bz in 0..DS { for bx in 0..DS {
            let mut s1 = 0.0; let mut s2 = 0.0;
            for dz in 0..block { for dx in 0..block {
                let i = (bz*block+dz)*GRID + (bx*block+dx);
                s1 += self.p1[i]; s2 += self.p2[i];
            }}
            let idx = bz*DS+bx;
            out[idx] = s1 / (block*block) as f64;
            out[DS*DS + idx] = s2 / (block*block) as f64;
        }}
        out
    }
    fn summary(&self) -> Vec<f64> {
        vec![
            self.p1.iter().sum::<f64>(),
            self.p2.iter().sum::<f64>(),
            self.cells.iter().filter(|c| c.alive).count() as f64,
        ]
    }
}

// ---- ridge 工具（Gram 一次、多目标复用）----

fn fit_std(x: &[Vec<f64>]) -> (Vec<f64>, Vec<f64>) {
    let n = x.len(); let k = x[0].len();
    let mut mean = vec![0.0f64; k]; let mut var = vec![0.0f64; k];
    for row in x { for a in 0..k { mean[a] += row[a]; } }
    for a in 0..k { mean[a] /= n as f64; }
    for row in x { for a in 0..k { let d = row[a]-mean[a]; var[a] += d*d; } }
    for a in 0..k { var[a] = (var[a]/n as f64).sqrt().max(1e-9); }
    (mean, var)
}
fn apply_std(x: &[Vec<f64>], mean: &[f64], std: &[f64]) -> Vec<Vec<f64>> {
    let k = mean.len();
    x.iter().map(|row| {
        let mut o = vec![0.0f64; k];
        for a in 0..k { o[a] = (row[a]-mean[a])/std[a]; }
        o
    }).collect()
}
fn gram(x: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let d = x[0].len();
    let mut g = vec![vec![0.0f64; d]; d];
    for row in x {
        for a in 0..d {
            let va = row[a];
            if va == 0.0 { continue; }
            let ra = &mut g[a];
            for b in a..d { ra[b] += va * row[b]; }
        }
    }
    for a in 0..d { for b in 0..a { g[a][b] = g[b][a]; } }
    g
}
fn xty(x: &[Vec<f64>], y: &[f64]) -> Vec<f64> {
    let d = x[0].len();
    let mut v = vec![0.0f64; d];
    for (row, &yy) in x.iter().zip(y) {
        for a in 0..d { v[a] += row[a]*yy; }
    }
    v
}
// 解 (G+λI) w = b
fn solve(g: &[Vec<f64>], b: &[f64], lambda: f64) -> Vec<f64> {
    let k = b.len();
    let mut aug: Vec<Vec<f64>> = (0..k).map(|a| {
        let mut r = g[a].clone();
        r[a] += lambda;
        r.push(b[a]);
        r
    }).collect();
    for c in 0..k {
        let mut piv = c;
        for r in (c+1)..k { if aug[r][c].abs() > aug[piv][c].abs() { piv = r; } }
        aug.swap(c, piv);
        if aug[c][c].abs() < 1e-12 { continue; }
        for r in (c+1)..k {
            let f = aug[r][c] / aug[c][c];
            if f != 0.0 { for cc in c..=k { aug[r][cc] -= f * aug[c][cc]; } }
        }
    }
    let mut w = vec![0.0f64; k];
    for c in (0..k).rev() {
        if aug[c][c].abs() < 1e-12 { continue; }
        let mut s = aug[c][k];
        for cc in (c+1)..k { s -= aug[c][cc] * w[cc]; }
        w[c] = s / aug[c][c];
    }
    w
}
fn predict(x: &[Vec<f64>], w: &[f64]) -> Vec<f64> {
    let d = w.len();
    x.iter().map(|row| {
        let mut s = 0.0;
        for a in 0..d { s += row[a]*w[a]; }
        s
    }).collect()
}
fn r2(y: &[f64], pred: &[f64]) -> f64 {
    let n = y.len();
    let my = y.iter().sum::<f64>() / n as f64;
    let mut sst = 0.0; let mut sse = 0.0;
    for i in 0..n { sst += (y[i]-my).powi(2); sse += (y[i]-pred[i]).powi(2); }
    if sst < 1e-12 { 0.0 } else { 1.0 - sse/sst }
}

struct FeatSet { name: &'static str, tr: Vec<Vec<f64>>, te: Vec<Vec<f64>> }

fn make_set(name: &'static str, raw: &[Vec<f64>], n_tr: usize) -> FeatSet {
    let (m, s) = fit_std(&raw[..n_tr]);
    let tr = apply_std(&raw[..n_tr], &m, &s);
    let te = apply_std(&raw[n_tr..], &m, &s);
    FeatSet { name, tr, te }
}

// 一次拟合 + 测试 R²（目标在 train 上中心化）
fn eval_target(fs: &FeatSet, y_tr: &[f64], y_te: &[f64], lambda: f64) -> f64 {
    let g = gram(&fs.tr);
    let my = y_tr.iter().sum::<f64>() / y_tr.len() as f64;
    let yc: Vec<f64> = y_tr.iter().map(|v| v-my).collect();
    let b = xty(&fs.tr, &yc);
    let w = solve(&g, &b, lambda);
    let pred: Vec<f64> = predict(&fs.te, &w).iter().map(|p| p+my).collect();
    r2(y_te, &pred)
}
// 同上但复用 Gram（多目标）
fn eval_target_g(g: &[Vec<f64>], fs: &FeatSet, y_tr: &[f64], y_te: &[f64], lambda: f64) -> (f64, Vec<f64>) {
    let my = y_tr.iter().sum::<f64>() / y_tr.len() as f64;
    let yc: Vec<f64> = y_tr.iter().map(|v| v-my).collect();
    let b = xty(&fs.tr, &yc);
    let w = solve(g, &b, lambda);
    let pred: Vec<f64> = predict(&fs.te, &w).iter().map(|p| p+my).collect();
    (r2(y_te, &pred), pred)
}

// PCA（v1 同款 power-iteration + deflation；谱定量以本轮 eigh 复核为后续项）
fn pca_fit(x: &[Vec<f64>], k_pcs: usize) -> (Vec<f64>, Vec<Vec<f64>>, Vec<f64>, f64) {
    let n = x.len(); let d = x[0].len();
    let mut mean = vec![0.0f64; d];
    for row in x { for a in 0..d { mean[a] += row[a]; } }
    for a in 0..d { mean[a] /= n as f64; }
    let mut cov = vec![vec![0.0f64; d]; d];
    for row in x {
        for a in 0..d {
            let da = row[a]-mean[a];
            if da == 0.0 { continue; }
            let ra = &mut cov[a];
            for b in a..d { ra[b] += da*(row[b]-mean[b]); }
        }
    }
    for a in 0..d { for b in 0..a { cov[a][b] = cov[b][a]; } }
    for a in 0..d { for b in 0..d { cov[a][b] /= n as f64; } }
    let mut rng = SplitMix64::new(2024);
    let mut v: Vec<Vec<f64>> = Vec::with_capacity(k_pcs);
    for k in 0..k_pcs {
        let mut vec: Vec<f64> = (0..d).map(|_| rng.next()-0.5).collect();
        for _ in 0..100 {
            for j in 0..k {
                let dot = vec.iter().zip(&v[j]).map(|(a,b)| a*b).sum::<f64>();
                for a in 0..d { vec[a] -= dot*v[j][a]; }
            }
            let mut nv = vec![0.0f64; d];
            for a in 0..d { let mut s = 0.0; for b in 0..d { s += cov[a][b]*vec[b]; } nv[a]=s; }
            let norm = nv.iter().map(|x| x*x).sum::<f64>().sqrt();
            if norm < 1e-12 { break; }
            for a in 0..d { nv[a] /= norm; }
            vec = nv;
        }
        v.push(vec);
    }
    let mut eig = vec![0.0f64; k_pcs];
    for (k, vec) in v.iter().enumerate() {
        let mut cv = vec![0.0f64; d];
        for a in 0..d { let mut s=0.0; for b in 0..d { s += cov[a][b]*vec[b]; } cv[a]=s; }
        eig[k] = vec.iter().zip(&cv).map(|(a,b)| a*b).sum::<f64>();
    }
    // 累计方差相对总方差（trace），不是相对 top-K 和（v1 的 cum 分母用错了）
    let trace: f64 = (0..d).map(|i| cov[i][i]).sum::<f64>().max(1e-12);
    let cum: Vec<f64> = eig.iter().scan(0.0, |acc, &e| { *acc += e; Some(*acc/trace) }).collect();
    // 收敛检查：前 10 个特征向量的残差 ||C v − λ v|| / |λ|
    let mut max_res = 0.0f64;
    for k in 0..k_pcs.min(10) {
        let mut cv = vec![0.0f64; d];
        for a in 0..d { let mut s=0.0; for b in 0..d { s += cov[a][b]*v[k][b]; } cv[a]=s; }
        let res: f64 = cv.iter().zip(&v[k]).map(|(a,b)| (a - eig[k]*b).powi(2)).sum::<f64>().sqrt()
            / eig[k].abs().max(1e-12);
        if res > max_res { max_res = res; }
    }
    let at = |k: usize| if k < cum.len() { cum[k].min(1.0) } else { cum[cum.len()-1].min(1.0) };
    println!("SPECTRUM cum@3/10/16/50/128={:.3}/{:.3}/{:.3}/{:.3}/{:.3} conv_res_top10={:.2e}",
        at(2), at(9), at(15), at(49), at(127), max_res);
    (mean, v, cum, max_res)
}
fn pca_apply(x: &[Vec<f64>], mean: &[f64], v: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let d = mean.len(); let k = v.len();
    x.iter().map(|row| {
        let mut o = vec![0.0f64; k];
        for a in 0..k { let mut s=0.0; for b in 0..d { s += (row[b]-mean[b])*v[a][b]; } o[a]=s; }
        o
    }).collect()
}

// 线性异质储层（v1 同款）
fn linear_reservoir(r: &[f64]) -> Vec<Vec<f64>> {
    let k = FDIM;
    let mut gamma = vec![0.0f64; k];
    for i in 0..k {
        let u = i as f64 / (k-1) as f64;
        let decay = 0.15_f64 * (0.001_f64/0.15_f64).powf(u);
        gamma[i] = 1.0 - decay;
    }
    let mut x = vec![0.0f64; k];
    let mut out = Vec::with_capacity(r.len());
    for &rt in r {
        for i in 0..k { x[i] = gamma[i]*x[i] + (1.0-gamma[i])*rt; }
        out.push(x.clone());
    }
    out
}

// 简化 ESN：512 tanh 单元，稠密随机 W 谱半径 0.9，输入 z-score 后乘 gain（诊断参照，非杀线）
fn esn_features(r: &[f64], seed: u64, gain: f64, norm_end: usize) -> Vec<Vec<f64>> {
    let n = FDIM;
    let mut rng = SplitMix64::new(seed ^ 0xE5A);
    // 归一化统计量只用 train 之前（含 washout），不碰 test，避免泄漏。
    let ne = norm_end.min(r.len()).max(1);
    let rm = r[..ne].iter().sum::<f64>() / ne as f64;
    let rs = (r[..ne].iter().map(|x| (x-rm)*(x-rm)).sum::<f64>() / ne as f64).sqrt().max(1e-9);
    let mut w = vec![vec![0.0f64; n]; n];
    for i in 0..n { for j in 0..n {
        // Box-Muller 近似用两个均匀
        let u1 = rng.next().max(1e-12); let u2 = rng.next();
        w[i][j] = (-2.0*u1.ln()).sqrt() * (std::f64::consts::TAU*u2).cos();
    }}
    // 谱半径 power iteration
    let mut v = vec![1.0f64; n];
    let mut rho = 1.0;
    for _ in 0..60 {
        let mut nv = vec![0.0f64; n];
        for i in 0..n { let mut s=0.0; for j in 0..n { s += w[i][j]*v[j]; } nv[i]=s; }
        rho = nv.iter().map(|x| x*x).sum::<f64>().sqrt().max(1e-12);
        for i in 0..n { v[i] = nv[i]/rho; }
    }
    let scale = 0.9 / rho.max(1e-9);
    for i in 0..n { for j in 0..n { w[i][j] *= scale; } }
    let win: Vec<f64> = (0..n).map(|_| { let u1=rng.next().max(1e-12); let u2=rng.next();
        (-2.0*u1.ln()).sqrt()*(std::f64::consts::TAU*u2).cos() }).collect();
    let mut x = vec![0.0f64; n];
    let mut out = Vec::with_capacity(r.len());
    for &rt in r {
        let z = gain * (rt - rm) / rs;
        let mut nx = vec![0.0f64; n];
        for i in 0..n {
            let mut s = win[i]*z;
            for j in 0..n { s += w[i][j]*x[j]; }
            nx[i] = s.tanh();
        }
        x = nx;
        out.push(x.clone());
    }
    out
}

fn narma_target(s: &[f64]) -> (Vec<f64>, f64) {
    // u(t)=0.5 s(t)；标准 NARMA-10；返回 target[t] = y[t+1]
    let t_len = s.len();
    let u: Vec<f64> = s.iter().map(|v| 0.5*v).collect();
    let mut y = vec![0.0f64; t_len+1];
    let mut maxabs = 0.0f64;
    for t in 0..t_len {
        let mut sum = 0.0;
        for i in 0..=9 { if t >= i { sum += y[t-i]; } }
        let u9 = if t >= 9 { u[t-9] } else { 0.0 };
        y[t+1] = 0.3*y[t] + 0.05*y[t]*sum + 1.5*u9*u[t] + 0.1;
        if y[t+1].abs() > maxabs { maxabs = y[t+1].abs(); }
    }
    (y[1..].to_vec(), maxabs)
}

fn main() {
    let get = |k: &str, d: f64| -> f64 {
        std::env::args().position(|a| a==k).and_then(|i| std::env::args().nth(i+1)).and_then(|s| s.parse().ok()).unwrap_or(d)
    };
    let mode = std::env::args().position(|a| a=="--mode")
        .and_then(|i| std::env::args().nth(i+1)).unwrap_or_else(|| "pulse".to_string());
    let base = get("--base", 0.5);
    let amp = get("--amp", 5.0);
    let p_pulse = get("--p", 0.1);
    let t_total = get("--ticks", 24000.0) as usize;
    let seed = get("--seed", 7.0) as u64;
    let lambda = get("--lambda", 1.0);
    let esn_on = std::env::args().any(|a| a=="--esn");
    let k_pcs_full = 128;

    let washout = 4000;
    let split = washout + (t_total - washout) / 2;
    let n_tr = split - washout;

    // ---- 输入 ----
    let decouple = std::env::args().any(|a| a=="--decouple");
    let nocap = std::env::args().any(|a| a=="--nocap");
    let cap = get("--cap", 2.0);
    // 目标序列按 seed 播种：同一 seed 的各 arm 共享 s（配对设计），不同 seed 不同序列。
    let mut irng = SplitMix64::new(12345 ^ seed.wrapping_mul(0x9E3779B97F4A7C15));
    let mut s = Vec::with_capacity(t_total);
    if mode == "pulse" {
        for _ in 0..t_total {
            s.push(if irng.next() < p_pulse { 1.0 } else { 0.0 });
        }
    } else {
        for _ in 0..t_total { s.push(0.2 + 0.6*irng.next()); }
    }
    // 驱动序列：默认=任务信号 s；--decouple 时用同边缘的随机置换驱动世界，
    // 但任务目标仍用原 s。若 QMC 仍为正 → 不是输入历史驱动，是慢状态伪影。
    let s_drive: Vec<f64> = if decouple {
        let mut v = s.clone();
        let mut prng = SplitMix64::new(7777 + seed);
        for i in (1..v.len()).rev() { let j = (prng.next()*(i+1) as f64) as usize; v.swap(i,j); }
        v
    } else { s.clone() };
    let r: Vec<f64> = if mode == "pulse" {
        s_drive.iter().map(|&b| base + amp*b).collect()
    } else {
        s_drive.clone()
    };

    // ---- 组织 ----
    let mut w = World::new(seed, nocap, cap);
    let mut spatial: Vec<Vec<f64>> = Vec::with_capacity(t_total);
    let mut summary: Vec<Vec<f64>> = Vec::with_capacity(t_total);
    let mut sat_series = vec![0u64; t_total];
    let mut copy_series = vec![0u64; t_total];
    let mut alive_series = vec![0usize; t_total];
    let mut max_r_seen = 0.0f64;
    for t in 0..t_total {
        let (s0, c0) = (w.sat_events, w.copy_events);
        w.tick(r[t]);
        sat_series[t] = w.sat_events - s0;
        copy_series[t] = w.copy_events - c0;
        alive_series[t] = w.alive();
        if w.r.iter().cloned().fold(0.0, f64::max) > max_r_seen {
            max_r_seen = w.r.iter().cloned().fold(0.0, f64::max);
        }
        spatial.push(w.spatial_state());
        summary.push(w.summary());
    }

    // ---- 测量窗口 ----
    let idx: Vec<usize> = (washout..t_total).collect();
    let n_meas = idx.len();
    let n_te = n_meas - n_tr;
    let sub = |src: &[Vec<f64>]| -> Vec<Vec<f64>> { idx.iter().map(|&t| src[t].clone()).collect() };
    let sp_all = sub(&spatial);
    let su_all = sub(&summary);

    // 诊断
    let meanu = |v: &[u64], a: usize, b: usize| v[a..b].iter().sum::<u64>() as f64 / (b-a) as f64;
    let meanalive = |a: usize, b: usize| alive_series[a..b].iter().sum::<usize>() as f64 / (b-a) as f64;
    let cell_ticks_tr: u64 = (washout..split).map(|t| alive_series[t] as u64).sum();
    let cell_ticks_te: u64 = (split..t_total).map(|t| alive_series[t] as u64).sum();
    let sat_tr = sat_series[washout..split].iter().sum::<u64>() as f64 / cell_ticks_tr.max(1) as f64;
    let sat_te = sat_series[split..t_total].iter().sum::<u64>() as f64 / cell_ticks_te.max(1) as f64;
    let sat_all = (sat_series[washout..].iter().sum::<u64>() as f64)
        / (cell_ticks_tr + cell_ticks_te).max(1) as f64;
    let alive_tr = meanalive(washout, split);
    let alive_te = meanalive(split, t_total);
    let drift = (alive_te - alive_tr).abs() / alive_tr.max(1.0);
    let stationary = drift < 0.15;
    let copy_rate = meanu(&copy_series, washout, t_total);
    let pulses = s_drive[washout..].iter().sum::<f64>();
    let alive_sd = |a: usize, b: usize| {
        let m = meanalive(a, b);
        (alive_series[a..b].iter().map(|&v| (v as f64-m).powi(2)).sum::<f64>() / (b-a) as f64).sqrt()
    };
    let (alive_sd_tr, alive_sd_te) = (alive_sd(washout, split), alive_sd(split, t_total));
    let meanp = |col: usize, a: usize, b: usize| summary[a..b].iter().map(|r| r[col]).sum::<f64>() / (b-a) as f64;
    let p1_drift = (meanp(0, split, t_total) - meanp(0, washout, split)).abs() / meanp(0, washout, split).abs().max(1e-9);
    let p2_drift = (meanp(1, split, t_total) - meanp(1, washout, split)).abs() / meanp(1, washout, split).abs().max(1e-9);
    let alive_cap = alive_tr / N as f64;

    // ---- 特征集 ----
    let mut sets: Vec<FeatSet> = Vec::new();
    sets.push(make_set("summary", &su_all, n_tr));
    sets.push(make_set("spatial", &sp_all, n_tr));

    // PCA 空间态
    let (pca_mean, pca_v, pca_cum, pca_res) = pca_fit(&sp_all[..n_tr], k_pcs_full);
    let mut pca_sets: Vec<(usize, FeatSet)> = Vec::new();
    let mut pca_extra: Vec<FeatSet> = Vec::new();
    for kk in [3usize, 10, 16, 50, 128] {
        let proj = pca_apply(&sp_all, &pca_mean, &pca_v[..kk]);
        let name: &'static str = match kk { 3 => "sp3", 10 => "sp10", 16 => "sp16", 50 => "sp50", _ => "sp128" };
        pca_sets.push((kk, make_set(name, &proj, n_tr)));
        if kk == 10 || kk == 50 {
            // 空间场 + 活细胞数（计数不在 P1/P2 场里，是阈值/复制非线性载体）
            let mut raw: Vec<Vec<f64>> = Vec::with_capacity(proj.len());
            for (i, row) in proj.iter().enumerate() {
                let mut r = row.clone();
                r.push(su_all[i][2]);
                raw.push(r);
            }
            let nm: &'static str = if kk == 10 { "sp10alive" } else { "sp50alive" };
            pca_extra.push(make_set(nm, &raw, n_tr));
        }
    }

    let lr_all = linear_reservoir(&r);
    let lr_sub = sub(&lr_all);
    sets.push(make_set("lr", &lr_sub, n_tr));

    // input taps: s(t-k), k=0..24（线性天花板）
    let taps_all: Vec<Vec<f64>> = idx.iter().map(|&t| {
        (0..25).map(|k| if t >= k { s_drive[t-k] } else { 0.0 }).collect()
    }).collect();
    sets.push(make_set("taps", &taps_all, n_tr));
    // 定位载体：P 总量 vs 活细胞数（alive 不在 P 场中）
    let p_tot: Vec<Vec<f64>> = su_all.iter().map(|r| vec![r[0], r[1]]).collect();
    sets.push(make_set("p_tot", &p_tot, n_tr));
    let alive1: Vec<Vec<f64>> = su_all.iter().map(|r| vec![r[2]]).collect();
    sets.push(make_set("alive", &alive1, n_tr));
    sets.extend(pca_extra);
    // 线性天花板（taps）的 Gram 与标准化特征，供 product 目标残余化复用
    let taps_gram = gram(&sets[3].tr);
    let taps_tr_std = sets[3].tr.clone();
    let taps_te_std = sets[3].te.clone();
    // 把「二次目标」对输入历史的线性跨度做残余化（train 拟合，test 应用）。
    // 这样线性读出器按构造≈0；剩余方差才是纯二阶非线性容量（不受有限窗中心化泄漏污染）。
    let resid_l = |y_tr: &[f64], y_te: &[f64], lam: f64| -> (Vec<f64>, Vec<f64>) {
        let my = y_tr.iter().sum::<f64>() / y_tr.len() as f64;
        let yc: Vec<f64> = y_tr.iter().map(|v| v-my).collect();
        let b = xty(&taps_tr_std, &yc);
        let w = solve(&taps_gram, &b, lam);
        let ptr = predict(&taps_tr_std, &w);
        let pte = predict(&taps_te_std, &w);
        let rt = y_tr.iter().zip(&ptr).map(|(a,b)| a - b - my).collect();
        let re = y_te.iter().zip(&pte).map(|(a,b)| a - b - my).collect();
        (rt, re)
    };

    if esn_on {
        let gain = get("--esn-gain", 0.5);
        let esn_all = esn_features(&r, seed, gain, split);
        let esn_sub = sub(&esn_all);
        let (em, ev, _ecum, _eres) = pca_fit(&esn_sub[..n_tr], 64);
        for kk in [16usize, 64] {
            let proj = pca_apply(&esn_sub, &em, &ev[..kk]);
            let name: &'static str = if kk == 16 { "esn16" } else { "esn64" };
            sets.push(make_set(name, &proj, n_tr));
        }
    }

    // ---- 目标 ----
    // 目标序列按测量行（idx）构造
    let tgt_mc = |k: usize| -> (Vec<f64>, Vec<f64>) {
        let tr: Vec<f64> = idx[..n_tr].iter().map(|&t| s[t-k]).collect();
        let te: Vec<f64> = idx[n_tr..].iter().map(|&t| s[t-k]).collect();
        (tr, te)
    };
    // 生成式已知真均值：pulse 为 p，uniform 为 0.5。
    // 不能用 train 经验均值——有限窗 μ̂≠μ 会给 centered product 引入线性泄漏
    // （线性 taps 的 QMC 会被抬到 ~0.09），污染所有读出器。
    let mu_s: f64 = if mode == "pulse" { p_pulse } else { 0.5 };
    let tgt_prod = |a: usize, b: usize| -> (Vec<f64>, Vec<f64>) {
        let f = |&t: &usize| (s[t-a]-mu_s)*(s[t-b]-mu_s);
        (idx[..n_tr].iter().map(f).collect(), idx[n_tr..].iter().map(f).collect())
    };
    let (narma_all, narma_max) = narma_target(&s);
    let tgt_narma = || -> (Vec<f64>, Vec<f64>) {
        let tr: Vec<f64> = idx[..n_tr].iter().map(|&t| narma_all[t]).collect();
        let te: Vec<f64> = idx[n_tr..].iter().map(|&t| narma_all[t]).collect();
        (tr, te)
    };

    // 打印诊断
    println!("=== RUN mode={} seed={} base={:.3} amp={:.3} p={:.3} ticks={} ===", mode, seed, base, amp, p_pulse, t_total);
    println!("DIAG sat_frac={:.4} sat_tr={:.4} sat_te={:.4} alive_tr={:.1} alive_te={:.1} alive_sd_tr={:.1} alive_sd_te={:.1} alive_cap={:.3} drift={:.3} p1_drift={:.3} p2_drift={:.3} stationary={} copy_rate={:.1} pulses={:.0} max_r={:.1} narma_max={:.2}",
        sat_all, sat_tr, sat_te, alive_tr, alive_te, alive_sd_tr, alive_sd_te, alive_cap, drift, p1_drift, p2_drift, if stationary {1} else {0}, copy_rate, pulses, max_r_seen, narma_max);

    // ---- 记忆容量 ----
    println!("\n-- MC_total (k=0..24, 测试 R², λ={}) --", lambda);
    let mut mc_out: Vec<(String, f64)> = Vec::new();
    for fs in &sets {
        let g = gram(&fs.tr);
        let mut tot = 0.0;
        for k in 0..=24 {
            let (tr, te) = tgt_mc(k);
            let (v, _) = eval_target_g(&g, fs, &tr, &te, lambda);
            tot += v.max(0.0);
        }
        println!("   {:<9} : {:.3}", fs.name, tot);
        mc_out.push((fs.name.to_string(), tot));
    }
    for (kk, fs) in &pca_sets {
        let g = gram(&fs.tr);
        let mut tot = 0.0;
        for k in 0..=24 {
            let (tr, te) = tgt_mc(k);
            let (v, _) = eval_target_g(&g, fs, &tr, &te, lambda);
            tot += v.max(0.0);
        }
        println!("   {:<9} : {:.3}", fs.name, tot);
        mc_out.push((fs.name.to_string(), tot));
        let _ = kk;
    }

    // ---- 非线性任务 ----
    let null_for = |te: &[f64], pred: &[f64], perms: usize| -> (f64, f64, f64) {
        let mut rng = SplitMix64::new(999 + seed);
        let mut null = Vec::with_capacity(perms);
        for _ in 0..perms {
            let mut perm_idx: Vec<usize> = (0..te.len()).collect();
            for i in (1..perm_idx.len()).rev() { let j = (rng.next()*(i+1) as f64) as usize; perm_idx.swap(i,j); }
            let yp: Vec<f64> = perm_idx.iter().map(|&i| te[i]).collect();
            null.push(r2(&yp, pred));
        }
        null.sort_by(|a,b| a.partial_cmp(b).unwrap());
        let mean = null.iter().sum::<f64>() / null.len() as f64;
        let p999 = null[((null.len() as f64)*0.999) as usize];
        (mean, p999, null[null.len()-1])
    };
    let run_task = |name: &str, tr: &[f64], te: &[f64], perms: usize| -> Vec<(String, f64)> {
        println!("\n-- {} (测试 R², λ={}) --", name, lambda);
        let mut out = Vec::new();
        for fs in &sets {
            let g = gram(&fs.tr);
            let (v, pred) = eval_target_g(&g, fs, &tr, &te, lambda);
            println!("   {:<9} : {:.4}", fs.name, v);
            out.push((fs.name.to_string(), v));
            if fs.name == "lr" && perms > 0 {
                let (mean, p999, max) = null_for(&te, &pred, perms);
                println!("   [null lr] mean={:.5} p99.9={:.5} max={:.5}", mean, p999, max);
                out.push(("null_lr".to_string(), p999));
            }
        }
        for (kk, fs) in &pca_sets {
            let g = gram(&fs.tr);
            let (v, pred) = eval_target_g(&g, fs, &tr, &te, lambda);
            println!("   {:<9} : {:.4}", fs.name, v);
            out.push((fs.name.to_string(), v));
            if *kk == 10 && perms > 0 {
                let (mean, p999, max) = null_for(&te, &pred, perms);
                println!("   [null sp10] mean={:.5} p99.9={:.5} max={:.5}", mean, p999, max);
                out.push(("null_sp10".to_string(), p999));
            }
        }
        out
    };

    let (p23_raw_tr, p23_raw_te) = tgt_prod(2, 3);
    let (p23_tr, p23_te) = resid_l(&p23_raw_tr, &p23_raw_te, lambda);
    let p23 = run_task("product23 residual（纯二阶，线性跨度已扣除）", &p23_tr, &p23_te, 1000);
    let (p37_raw_tr, p37_raw_te) = tgt_prod(3, 7);
    let (p37_tr, p37_te) = resid_l(&p37_raw_tr, &p37_raw_te, lambda);
    let p37 = run_task("product37 residual（纯二阶）", &p37_tr, &p37_te, 1000);
    let (na_tr, na_te) = tgt_narma();
    let na = run_task("NARMA-10", &na_tr, &na_te, 0);

    // ---- QMC：二阶记忆容量 Σ_{k<l} max(R²((s(t-k)-μ)(s(t-l)-μ)), 0) ----
    // 扫全部 300 个 lag 对（k<l≤24），不做单对挑选；线性储层理论=0。
    println!("\n-- QMC 二阶记忆容量（全部 k<l≤24 对，Σ max(R²,0)）--");
    let mut qmc_out: Vec<(String, f64)> = Vec::new();
    {
        let mut tasks: Vec<&FeatSet> = Vec::new();
        for fs in &sets { tasks.push(fs); }
        for (_, fs) in &pca_sets { tasks.push(fs); }
        for fs in tasks {
            let g = gram(&fs.tr);
            let mut tot = 0.0;
            let mut top: Vec<(usize, usize, f64)> = Vec::new();
            let nullable = matches!(fs.name, "summary"|"p_tot"|"alive"|"sp3"|"sp10"|"sp50"|"sp128"|"sp10alive"|"sp50alive"|"lr"|"taps");
            let mut preds: Vec<Vec<f64>> = Vec::new();
            let mut tes: Vec<Vec<f64>> = Vec::new();
            for k in 0..=24usize { for l in (k+1)..=24usize {
                let f = |&t: &usize| (s[t-k]-mu_s)*(s[t-l]-mu_s);
                let tr0: Vec<f64> = idx[..n_tr].iter().map(f).collect();
                let te0: Vec<f64> = idx[n_tr..].iter().map(f).collect();
                let (tr, te) = resid_l(&tr0, &te0, lambda);
                let (v, pred) = eval_target_g(&g, fs, &tr, &te, lambda);
                tot += v.max(0.0);
                top.push((k, l, v));
                if nullable { preds.push(pred); tes.push(te); }
            }}
            top.sort_by(|a,b| b.2.partial_cmp(&a.2).unwrap());
            print!("   {:<9} : QMC={:.4}  top: ({},{})={:.4} ({},{})={:.4} ({},{})={:.4}",
                fs.name, tot, top[0].0, top[0].1, top[0].2, top[1].0, top[1].1, top[1].2, top[2].0, top[2].1, top[2].2);
            if nullable {
                // 联合置换零分布：同一置换打乱所有 lag 对的测试目标。
                // 主判据读出器 1000 次；其余 200 次。
                let primary = matches!(fs.name, "sp10"|"alive"|"taps");
                let n_perms = if primary { get("--perms", 1000.0) as usize } else { get("--perms2", 200.0) as usize };
                let n_test = tes[0].len();
                let mut rng = SplitMix64::new(4242 + seed);
                let mut nulls: Vec<f64> = Vec::with_capacity(n_perms);
                let mut perm: Vec<usize> = (0..n_test).collect();
                for _ in 0..n_perms {
                    for i in (1..n_test).rev() { let j = (rng.next()*(i+1) as f64) as usize; perm.swap(i,j); }
                    let mut tot_p = 0.0;
                    for (pred, te) in preds.iter().zip(&tes) {
                        let yp: Vec<f64> = perm.iter().map(|&i| te[i]).collect();
                        tot_p += r2(&yp, pred).max(0.0);
                    }
                    nulls.push(tot_p);
                }
                nulls.sort_by(|a,b| a.partial_cmp(b).unwrap());
                let p99 = nulls[((n_perms as f64)*0.99) as usize];
                let nmean = nulls.iter().sum::<f64>()/(n_perms as f64);
                print!("  [null mean={:.4} p99={:.4}]", nmean, p99);
                qmc_out.push((format!("nullmean_{}", fs.name), nmean));
                qmc_out.push((format!("null_{}", fs.name), p99));
                qmc_out.push((format!("qmcdebias_{}", fs.name), tot - nmean));
                // 循环移位 null（保目标联合结构；对慢变量载体 alive 的额外保险）
                if matches!(fs.name, "sp10"|"alive") {
                    let n_shift = 1000;
                    let mut srng = SplitMix64::new(8181 + seed);
                    let mut sh: Vec<f64> = Vec::with_capacity(n_shift);
                    for _ in 0..n_shift {
                        let off = 1 + (srng.next()*(n_test-1) as f64) as usize;
                        let mut tot_s = 0.0;
                        for (pred, te) in preds.iter().zip(&tes) {
                            let yp: Vec<f64> = (0..n_test).map(|i| te[(i+off)%n_test]).collect();
                            tot_s += r2(&yp, pred).max(0.0);
                        }
                        sh.push(tot_s);
                    }
                    sh.sort_by(|a,b| a.partial_cmp(b).unwrap());
                    let sp99 = sh[(n_shift as f64*0.99) as usize];
                    print!(" [shift-p99={:.4}]", sp99);
                    qmc_out.push((format!("nullshift_{}", fs.name), sp99));
                }
                println!();
            } else {
                println!();
            }
            qmc_out.push((fs.name.to_string(), tot));
        }
    }

    // QMC 的 λ 敏感性（sp10 / alive，共 300 对，λ∈{0.1,1,10}）
    println!("\n-- QMC λ 敏感性 --");
    for nm in ["sp10", "alive"] {
        let fs_opt = pca_sets.iter().find(|(_,f)| f.name == nm).map(|(_,f)| f)
            .or_else(|| sets.iter().find(|f| f.name == nm));
        if let Some(fs) = fs_opt {
            let g = gram(&fs.tr);
            print!("   {:<9}:", nm);
            for lam in [0.1, 1.0, 10.0] {
                let mut tot = 0.0;
                for k in 0..=24usize { for l in (k+1)..=24usize {
                    let f = |&t: &usize| (s[t-k]-mu_s)*(s[t-l]-mu_s);
                    let tr0: Vec<f64> = idx[..n_tr].iter().map(f).collect();
                    let te0: Vec<f64> = idx[n_tr..].iter().map(f).collect();
                    let (tr, te) = resid_l(&tr0, &te0, lam);
                    let (v, _) = eval_target_g(&g, fs, &tr, &te, lam);
                    tot += v.max(0.0);
                }}
                print!(" λ{}={:.4}", lam, tot);
                if lam == 0.1 { qmc_out.push((format!("qmc0.1_{}", nm), tot)); }
                if lam == 10.0 { qmc_out.push((format!("qmc10_{}", nm), tot)); }
            }
            println!();
        }
    }

    // λ 扫描（product23 residual，sp10 / alive / lr）
    println!("\n-- λ 扫描 product23 --");
    for nm in ["sp10", "alive", "lr"] {
        let fs_opt = pca_sets.iter().find(|(_,f)| f.name == nm).map(|(_,f)| f)
            .or_else(|| sets.iter().find(|f| f.name == nm));
        if let Some(fs) = fs_opt {
            let g = gram(&fs.tr);
            print!("   {:<9}:", fs.name);
            for lam in [0.1, 1.0, 10.0, 100.0] {
                let (v, _) = eval_target_g(&g, fs, &p23_tr, &p23_te, lam);
                print!(" λ{}={:.4}", lam, v);
            }
            println!();
        }
    }

    // ---- 扁平化结果行（供聚合） ----
    println!("\nKEY seed={} mode={} base={} amp={} p={} decouple={} nocap={} cap={} sat={:.4} alive_tr={:.1} alive_te={:.1} alive_sd_tr={:.1} alive_sd_te={:.1} alive_cap={:.3} p1_drift={:.3} p2_drift={:.3} stationary={} narma_max={:.2}",
        seed, mode, base, amp, p_pulse, if decouple {1} else {0}, if nocap {1} else {0}, cap,
        sat_all, alive_tr, alive_te, alive_sd_tr, alive_sd_te, alive_cap, p1_drift, p2_drift, if stationary {1} else {0}, narma_max);
    println!("KEY pca_cum3={:.3} cum10={:.3} cum16={:.3} cum50={:.3} cum128={:.3} conv_res={:.2e}",
        pca_cum[2].min(1.0), pca_cum[9].min(1.0), pca_cum[15].min(1.0), pca_cum[49].min(1.0), pca_cum[127].min(1.0), pca_res);
    print!("KEY mc");
    for (name, v) in &mc_out { print!(" {}={:.4}", name, v); }
    println!();
    for (tag, v) in [("nl23", &p23), ("nl37", &p37), ("narma", &na)] {
        print!("KEY {}", tag);
        for (name, x) in v.iter() { print!(" {}={:.5}", name, x); }
        println!();
    }
    print!("KEY qmc");
    for (name, x) in &qmc_out { print!(" {}={:.4}", name, x); }
    println!();
    println!();
}
