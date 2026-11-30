//! ③ 高维空间态容量化验 (v1)。
//!
//! 测组织高维空间态(P1/P2 场下采样 16×16=512 维)是否具备 reservoir 容量:
//!   1. 记忆容量 (Jaeger MC): 线性读出重建 R(t-k), k=0..24
//!   2. 非线性容量 (NARMA-10): 线性读出预测 NARMA-10 目标
//! 对照: summary3(总量) / linear_reservoir(512 漏积分器, 异质时间尺度).
//! 杀线见 docs/PREREGISTRATION-L3-子目标3-③高维空间态容量化验.md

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
const DS: usize = 16;            // 下采样网格
const FDIM: usize = DS * DS * 2; // P1 场 + P2 场 = 512

#[derive(Clone, Copy)]
struct Cell { has_r1: bool, has_r2: bool, alive: bool }

struct World {
    r: Vec<f64>, p1: Vec<f64>, p2: Vec<f64>, cells: Vec<Cell>, rng: SplitMix64,
}

fn diffuse(f: &mut Vec<f64>, diff: f64) {
    let old = f.clone();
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
    fn new() -> World {
        let mut w = World {
            r: vec![0.0; N], p1: vec![0.0; N], p2: vec![0.0; N],
            cells: vec![Cell { has_r1: true, has_r2: true, alive: false }; N],
            rng: SplitMix64::new(7),
        };
        for z in 0..GRID { for x in 0..GRID {
            if (x+z)%2==0 { w.cells[z*GRID+x].alive = true; w.p1[z*GRID+x] = 3.0; w.p2[z*GRID+x] = 3.0; }
        }}
        w
    }
    // 注入资源 r_t，跑一个 tick。之后 self.p1/self.p2 是当前产物场。
    fn tick(&mut self, r_t: f64) {
        let mut rng = self.rng;
        for i in 0..N { self.r[i] += r_t; }
        for i in 0..N {
            if !self.cells[i].alive { continue; }
            let c = self.cells[i];
            if !c.has_r1 && !c.has_r2 { self.cells[i].alive = false; continue; }
            let u = self.r[i].min(2.0);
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
    // 下采样 P1/P2 场到 DS×DS，拼接成 FDIM 维。
    fn spatial_state(&self) -> Vec<f64> {
        let mut out = vec![0.0f64; FDIM];
        let block = GRID / DS; // 4
        for bz in 0..DS { for bx in 0..DS {
            let mut s1 = 0.0; let mut s2 = 0.0;
            for dz in 0..block { for dx in 0..block {
                let i = (bz*block+dz)*GRID + (bx*block+dx);
                s1 += self.p1[i]; s2 += self.p2[i];
            }}
            let idx = bz*DS+bx;
            out[idx] = s1 / (block*block) as f64;
            out[DSD() + idx] = s2 / (block*block) as f64;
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
const fn DSD() -> usize { DS * DS }

// —— ridge 回归工具 ——

// 特征标准化(用 train 统计), 返回 (标准化后 train, mean, std)
fn std_train(x: &[Vec<f64>]) -> (Vec<Vec<f64>>, Vec<f64>, Vec<f64>) {
    let n = x.len(); let k = x[0].len();
    let mut mean = vec![0.0f64; k]; let mut var = vec![0.0f64; k];
    for i in 0..n { for a in 0..k { mean[a] += x[i][a]; } }
    for a in 0..k { mean[a] /= n as f64; }
    for i in 0..n { for a in 0..k { let d = x[i][a]-mean[a]; var[a] += d*d; } }
    for a in 0..k { var[a] = (var[a]/n as f64).sqrt().max(1e-9); }
    let mut xs = vec![vec![0.0f64; k]; n];
    for i in 0..n { for a in 0..k { xs[i][a] = (x[i][a]-mean[a])/var[a]; } }
    (xs, mean, var)
}
fn std_apply(x: &[Vec<f64>], mean: &[f64], std: &[f64]) -> Vec<Vec<f64>> {
    let n = x.len(); let k = x[0].len();
    let mut xs = vec![vec![0.0f64; k]; n];
    for i in 0..n { for a in 0..k { xs[i][a] = (x[i][a]-mean[a])/std[a]; } }
    xs
}
// ridge: 解 (X^T X + λI) w = X^T y, 返回 w (k 维, 不含 bias, 目标已中心化)
fn ridge_solve(x: &[Vec<f64>], y: &[f64], lambda: f64) -> Vec<f64> {
    let n = y.len(); let k = x[0].len();
    let mut xtx = vec![vec![0.0f64; k]; k];
    let mut xty = vec![0.0f64; k];
    for i in 0..n {
        for a in 0..k {
            xty[a] += x[i][a] * y[i];
            for b in 0..k { xtx[a][b] += x[i][a] * x[i][b]; }
        }
    }
    for a in 0..k { xtx[a][a] += lambda; }
    // 高斯消元
    let mut aug: Vec<Vec<f64>> = (0..k).map(|a| { let mut r = xtx[a].clone(); r.push(xty[a]); r }).collect();
    for c in 0..k {
        let mut piv = c;
        for r in (c+1)..k { if aug[r][c].abs() > aug[piv][c].abs() { piv = r; } }
        aug.swap(c, piv);
        if aug[c][c].abs() < 1e-12 { continue; }
        for r in (c+1)..k {
            let f = aug[r][c] / aug[c][c];
            for cc in c..=k { aug[r][cc] -= f * aug[c][cc]; }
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
    let n = x.len(); let k = x[0].len();
    let mut y = vec![0.0f64; n];
    for i in 0..n { let mut s = 0.0; for a in 0..k { s += x[i][a]*w[a]; } y[i] = s; }
    y
}
fn r2(y: &[f64], pred: &[f64]) -> f64 {
    let n = y.len();
    let my = y.iter().sum::<f64>() / n as f64;
    let mut sst = 0.0; let mut sse = 0.0;
    for i in 0..n { sst += (y[i]-my).powi(2); sse += (y[i]-pred[i]).powi(2); }
    if sst < 1e-12 { 0.0 } else { 1.0 - sse/sst }
}

// 一次完整 ridge 评估: train 拟合, test 上预测, 返回 test R² (目标中心化于 train)
fn eval_ridge(ftr: &[Vec<f64>], tgt: &[f64], split: usize, lambda: f64) -> f64 {
    let (xtr, mean, std) = std_train(&ftr[..split].to_vec());
    let ytr = &tgt[..split];
    let mytr = ytr.iter().sum::<f64>() / ytr.len() as f64;
    let yc: Vec<f64> = ytr.iter().map(|v| v - mytr).collect();
    let w = ridge_solve(&xtr, &yc, lambda);
    let xte = std_apply(&ftr[split..].to_vec(), &mean, &std);
    let pred: Vec<f64> = predict(&xte, &w).iter().map(|p| p + mytr).collect();
    r2(&tgt[split..], &pred)
}

// PCA: 返回 (mean, 协方差 cov[d][d], top-K 特征向量 V[d][k])。协方差 + power iteration + 去相关。
fn pca_fit(x: &[Vec<f64>], k_pcs: usize) -> (Vec<f64>, Vec<Vec<f64>>, Vec<Vec<f64>>) {
    let n = x.len(); let d = x[0].len();
    let mut mean = vec![0.0f64; d];
    for i in 0..n { for a in 0..d { mean[a] += x[i][a]; } }
    for a in 0..d { mean[a] /= n as f64; }
    let mut cov = vec![vec![0.0f64; d]; d];
    for i in 0..n {
        for a in 0..d {
            let da = x[i][a] - mean[a];
            if da == 0.0 { continue; }
            for b in 0..d { cov[a][b] += da * (x[i][b] - mean[b]); }
        }
    }
    for a in 0..d { for b in 0..d { cov[a][b] /= n as f64; } }
    let mut rng = SplitMix64::new(2024);
    let mut v: Vec<Vec<f64>> = Vec::with_capacity(k_pcs);
    for k in 0..k_pcs {
        let mut vec: Vec<f64> = (0..d).map(|_| rng.next() - 0.5).collect();
        for _ in 0..200 {
            for j in 0..k {
                let dot = vec.iter().zip(&v[j]).map(|(a,b)| a*b).sum::<f64>();
                for a in 0..d { vec[a] -= dot * v[j][a]; }
            }
            let mut nv = vec![0.0f64; d];
            for a in 0..d { let mut s = 0.0; for b in 0..d { s += cov[a][b]*vec[b]; } nv[a] = s; }
            let norm = nv.iter().map(|x| x*x).sum::<f64>().sqrt();
            if norm < 1e-12 { break; }
            for a in 0..d { nv[a] /= norm; }
            vec = nv;
        }
        v.push(vec);
    }
    (mean, cov, v)
}
fn pca_apply(x: &[Vec<f64>], mean: &[f64], v: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let n = x.len(); let d = x[0].len(); let k = v.len();
    let mut out = vec![vec![0.0f64; k]; n];
    for i in 0..n {
        for a in 0..k {
            let mut s = 0.0;
            for b in 0..d { s += (x[i][b]-mean[b]) * v[a][b]; }
            out[i][a] = s;
        }
    }
    out
}

// 记忆容量总量: Σ_{k=0..kmax} max(R²(重建 R[t-k]), 0)
fn mc_total(ftr: &[Vec<f64>], r: &[f64], idx: &[usize], n_tr: usize, lambda: f64, kmax: usize) -> f64 {
    let mut tot = 0.0;
    for k in 0..=kmax {
        let tgt: Vec<f64> = idx.iter().map(|&t| r[t - k]).collect();
        tot += eval_ridge(ftr, &tgt, n_tr, lambda).max(0.0);
    }
    tot
}

fn main() {
    let get = |k: &str, d: f64| -> f64 {
        std::env::args().position(|a| a==k).and_then(|i| std::env::args().nth(i+1)).and_then(|s| s.parse().ok()).unwrap_or(d)
    };
    let t_total = get("--ticks", 12000.0) as usize;
    let lambda = get("--lambda", 1.0);

    let washout = 2000;
    let split = washout + (t_total - washout) / 2; // 训练/测试分界(索引)

    // 输入: uniform[0.2,0.8] i.i.d. (振幅足够维持组织存活; 上限<2 避免消费饱和, 保持线性工作区)
    let mut rng = SplitMix64::new(12345);
    let r: Vec<f64> = (0..t_total).map(|_| 0.2 + 0.6 * rng.next()).collect();

    // 组织: 记录 spatial512 + summary3
    let mut w = World::new();
    let mut spatial: Vec<Vec<f64>> = Vec::with_capacity(t_total);
    let mut summary: Vec<Vec<f64>> = Vec::with_capacity(t_total);
    for t in 0..t_total {
        w.tick(r[t]);
        if t % 2000 == 0 || t == t_total-1 {
            eprintln!("  [t={}] alive={}", t, w.cells.iter().filter(|c| c.alive).count());
        }
        spatial.push(w.spatial_state());
        summary.push(w.summary());
    }

    // 线性储层: 512 漏积分器, 异质时间尺度(对数均匀 γ∈[0.85,0.999])
    let k_res = FDIM;
    let mut gamma = vec![0.0f64; k_res];
    for i in 0..k_res {
        let u = i as f64 / (k_res-1) as f64;
        // 1-γ 从 0.15 (快) 到 0.001 (慢), 对数均匀
        let decay = 0.15_f64 * (0.001_f64/0.15_f64).powf(u);
        gamma[i] = 1.0 - decay;
    }
    let mut x = vec![0.0f64; k_res];
    let mut lr: Vec<Vec<f64>> = Vec::with_capacity(t_total);
    for t in 0..t_total {
        for i in 0..k_res { x[i] = gamma[i]*x[i] + (1.0-gamma[i])*r[t]; }
        lr.push(x.clone());
    }

    // 特征矩阵一次性构造(索引 washout..t_total)
    let idx_mem: Vec<usize> = (washout..t_total).collect();
    let build = |idx: &Vec<usize>, src: &Vec<Vec<f64>>| -> Vec<Vec<f64>> {
        idx.iter().map(|&t| src[t].clone()).collect()
    };
    let f_sp = build(&idx_mem, &spatial);
    let f_su = build(&idx_mem, &summary);
    let f_lr = build(&idx_mem, &lr);
    let n_tr = split - washout;

    println!("=== 诊断 ===");
    println!("  t_total={} washout={} train={} test={} lambda={}", t_total, washout, n_tr, idx_mem.len()-n_tr, lambda);
    println!("  组织末尾 alive={} P1_total={:.1} P2_total={:.1}",
        w.cells.iter().filter(|c| c.alive).count(),
        w.p1.iter().sum::<f64>(), w.p2.iter().sum::<f64>());

    // 组织空间态 PCA 拟合(train 上), 供 K∈{3,10,50,128} 截断
    let k_pca = 128;
    let (pca_mean, pca_cov, pca_v) = pca_fit(&f_sp[..n_tr].to_vec(), k_pca);
    // 谱能量分布: λ_k = v_k^T cov v_k, 累计方差占比
    let mut eigvals = vec![0.0f64; k_pca];
    for (k, vec) in pca_v.iter().enumerate() {
        let mut cv = vec![0.0f64; FDIM];
        for a in 0..FDIM { let mut s=0.0; for b in 0..FDIM { s += pca_cov[a][b]*vec[b]; } cv[a]=s; }
        eigvals[k] = vec.iter().zip(&cv).map(|(a,b)| a*b).sum::<f64>();
    }
    let tot_var: f64 = eigvals.iter().sum::<f64>().max(1e-12);
    let cum: Vec<f64> = eigvals.iter().scan(0.0, |acc, &e| { *acc += e; Some(*acc/tot_var) }).collect();
    println!("  空间态谱能量(前10 PC 累计方差占比): {:?}",
        (0..10).map(|i| format!("{:.2}", cum[i])).collect::<Vec<_>>());

    // 记忆容量
    println!("\n=== 记忆容量 MC_total (Σ k=0..24 max(R²,0), 测试集) ===");
    let mc_su = mc_total(&f_su, &r, &idx_mem, n_tr, lambda, 24);
    let mc_lr = mc_total(&f_lr, &r, &idx_mem, n_tr, lambda, 24);
    println!("  summary3         : {:.3}", mc_su);
    println!("  linear_reservoir : {:.3}", mc_lr);
    for kk in [3usize, 10, 50, 128] {
        let v_sub: Vec<Vec<f64>> = pca_v[..kk].to_vec();
        let f_pca = pca_apply(&f_sp, &pca_mean, &v_sub);
        let mc = mc_total(&f_pca, &r, &idx_mem, n_tr, lambda, 24);
        println!("  spatial PCA-{:3}   : {:.3}", kk, mc);
    }

    // 非线性记忆: 交叉积 R(t-3)·R(t-7)
    //   (a) 未 center: 含线性成分(输入均值 0.5 → Cov(R3, R3·R7)=E[R]Var[R]≠0), 只测记忆不测非线性。
    //   (b) center: (R3-0.5)(R7-0.5), 线性投影严格为 0, 才测「线性读出器做不到的纯非线性」。
    // codex 审 Q3: (a) 94.3% 方差是线性成分, 不能当非线性检验; 必须用 (b)。
    println!("\n=== 非线性记忆 R(t-3)·R(t-7) (测试集 R²) ===");
    println!("  [未 center, 含线性成分 → 实为记忆检验]");
    let tgt_nl: Vec<f64> = idx_mem.iter().map(|&t| r[t-3]*r[t-7]).collect();
    let nl_su = eval_ridge(&f_su, &tgt_nl, n_tr, lambda);
    let nl_lr = eval_ridge(&f_lr, &tgt_nl, n_tr, lambda);
    println!("    summary3         : {:.4}", nl_su);
    println!("    linear_reservoir : {:.4}", nl_lr);
    for kk in [3usize, 10, 50, 128] {
        let v_sub: Vec<Vec<f64>> = pca_v[..kk].to_vec();
        let f_pca = pca_apply(&f_sp, &pca_mean, &v_sub);
        let nl = eval_ridge(&f_pca, &tgt_nl, n_tr, lambda);
        println!("    spatial PCA-{:3}   : {:.4}", kk, nl);
    }
    println!("  [center, 纯非线性: (R3-0.5)(R7-0.5), 线性天花板=0]");
    let r_mean = 0.5;
    let tgt_nlc: Vec<f64> = idx_mem.iter().map(|&t| (r[t-3]-r_mean)*(r[t-7]-r_mean)).collect();
    let nlc_su = eval_ridge(&f_su, &tgt_nlc, n_tr, lambda);
    let nlc_lr = eval_ridge(&f_lr, &tgt_nlc, n_tr, lambda);
    println!("    summary3         : {:.4}", nlc_su);
    println!("    linear_reservoir : {:.4} (应为≈0, 验证纯线性)", nlc_lr);
    for kk in [3usize, 10, 50, 128] {
        let v_sub: Vec<Vec<f64>> = pca_v[..kk].to_vec();
        let f_pca = pca_apply(&f_sp, &pca_mean, &v_sub);
        let nlc = eval_ridge(&f_pca, &tgt_nlc, n_tr, lambda);
        println!("    spatial PCA-{:3}   : {:.4}", kk, nlc);
    }

    println!("\n杀线判读:");
    println!("  K1 spatial 高维是否救回记忆: 看 spatial PCA-* 的 MC_total 是否 > summary3 ({:.3})", mc_su);
    println!("  K2 组织记忆 vs 线性异质储层: summary={:.3} vs linear_reservoir={:.3} (比={:.3})", mc_su, mc_lr, mc_su/mc_lr.max(1e-9));
    println!("  K3(center) 组织非线性是否有用: 看 spatial PCA-* 的 center 非线性 R² 是否 > 0 (linear_reservoir≈{:.4})", nlc_lr);
}
