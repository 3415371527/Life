//! ③ 廉价容量化验：组织动力学能否预测资源场，胜过 AR1 / 线性滤波平凡基线。
//!
//! 资源 R(t) = AR2 过程（非马尔可夫，AR1 预测不完美）。
//! 组织（incompatible optima 细胞 + AND 门 + 产物衰减）状态是资源历史的非线性函数。
//! 对比 R(t+1) 的三种线性预测：
//!   (a) AR1：只用 R(t)
//!   (b) 线性滤波：用 [R(t), R(t-1), R(t-2)]（同维线性零模型）
//!   (c) 组织读出：用组织状态 [P1_total, P2_total, alive]
//! 若 (c) 胜过 (b)，组织有「非线性预测容量」（不是线性滤波）。

use std::env::args;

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
            rng: SplitMix64::new(0),
        };
        for z in 0..GRID { for x in 0..GRID {
            if (x+z)%2==0 { w.cells[z*GRID+x].alive = true; w.p1[z*GRID+x] = 3.0; w.p2[z*GRID+x] = 3.0; }
        }}
        w
    }
    // 注入资源 r_t，跑一个 tick，返回 (P1_total, P2_total, alive)
    fn tick(&mut self, r_t: f64) -> (f64, f64, usize) {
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
        // 复制（AND 门，θ=3）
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
        let (p1,p2) = (self.p1.iter().sum::<f64>(), self.p2.iter().sum::<f64>());
        let alive = self.cells.iter().filter(|c| c.alive).count();
        (p1, p2, alive)
    }
}

// 最小二乘线性回归：X (n×k) → y (n)，返回系数 + MSE
fn linreg(x: &Vec<Vec<f64>>, y: &Vec<f64>) -> (Vec<f64>, f64) {
    let n = y.len(); let k = x[0].len();
    // 加 bias 列
    let mut xb: Vec<Vec<f64>> = x.iter().map(|row| { let mut r = row.clone(); r.push(1.0); r }).collect();
    let kp = k + 1;
    // X^T X (kp×kp), X^T y (kp)
    let mut xtx = vec![vec![0.0f64; kp]; kp];
    let mut xty = vec![0.0f64; kp];
    for i in 0..n {
        for a in 0..kp {
            xty[a] += xb[i][a] * y[i];
            for b in 0..kp { xtx[a][b] += xb[i][a] * xb[i][b]; }
        }
    }
    // 高斯消元解 xtx·w = xty
    let mut aug: Vec<Vec<f64>> = (0..kp).map(|a| { let mut r = xtx[a].clone(); r.push(xty[a]); r }).collect();
    for c in 0..kp {
        let mut piv = c;
        for r in (c+1)..kp { if aug[r][c].abs() > aug[piv][c].abs() { piv = r; } }
        aug.swap(c, piv);
        if aug[c][c].abs() < 1e-12 { continue; }
        for r in (c+1)..kp {
            let f = aug[r][c] / aug[c][c];
            for cc in c..=kp { aug[r][cc] -= f * aug[c][cc]; }
        }
    }
    let mut w = vec![0.0f64; kp];
    for c in (0..kp).rev() {
        if aug[c][c].abs() < 1e-12 { continue; }
        let mut s = aug[c][kp];
        for cc in (c+1)..kp { s -= aug[c][cc] * w[cc]; }
        w[c] = s / aug[c][c];
    }
    let mut mse = 0.0;
    for i in 0..n {
        let mut pred = 0.0;
        for a in 0..kp { pred += xb[i][a] * w[a]; }
        mse += (pred - y[i]).powi(2);
    }
    mse /= n as f64;
    (w, mse)
}

fn main() {
    let get = |k: &str, d: f64| -> f64 {
        args().position(|a| a==k).and_then(|i| args().nth(i+1)).and_then(|s| s.parse().ok()).unwrap_or(d)
    };
    let t_total = get("--ticks", 20000.0) as usize;

    // AR2 资源过程
    let mut rng = SplitMix64::new(42);
    let mut r = vec![1.0f64; t_total];
    for t in 2..t_total {
        r[t] = (0.5*r[t-1] + 0.3*r[t-2] + (rng.next()*2.0-1.0)*0.3).max(0.1);
    }

    // 跑组织，记录状态
    let mut w = World::new();
    let mut p1s = vec![0.0f64; t_total];
    let mut p2s = vec![0.0f64; t_total];
    let mut als = vec![0usize; t_total];
    for t in 0..t_total {
        let (p1, p2, a) = w.tick(r[t]);
        p1s[t] = p1; p2s[t] = p2; als[t] = a;
    }

    // 目标：预测 r(t+1)
    let split = t_total / 2;
    let y: Vec<f64> = (2..split).map(|t| r[t+1]).collect();
    // (a) AR1: 只用 r(t)
    let x_ar1: Vec<Vec<f64>> = (2..split).map(|t| vec![r[t]]).collect();
    // (b) 线性滤波: r(t), r(t-1), r(t-2)
    let x_lin: Vec<Vec<f64>> = (2..split).map(|t| vec![r[t], r[t-1], r[t-2]]).collect();
    // (c) 组织读出: p1(t), p2(t), alive(t)
    let x_tis: Vec<Vec<f64>> = (2..split).map(|t| vec![p1s[t], p2s[t], als[t] as f64]).collect();
    // (d) 联合: r(t) + 组织状态
    let x_both: Vec<Vec<f64>> = (2..split).map(|t| vec![r[t], p1s[t], p2s[t], als[t] as f64]).collect();

    let (_, mse_ar1) = linreg(&x_ar1, &y);
    let (_, mse_lin) = linreg(&x_lin, &y);
    let (_, mse_tis) = linreg(&x_tis, &y);
    let (_, mse_both) = linreg(&x_both, &y);

    println!("预测 r(t+1) 的 MSE（越低越好）：");
    println!("  (a) AR1 只用 r(t)          : {:.4}", mse_ar1);
    println!("  (b) 线性滤波 r(t-2..t)     : {:.4}", mse_lin);
    println!("  (c) 组织状态 p1/p2/alive   : {:.4}", mse_tis);
    println!("  (d) r(t)+组织状态           : {:.4}", mse_both);
    println!("  组织超 AR1: {:.3}x", mse_ar1/mse_tis);
    println!("  组织超线性滤波: {:.3}x", mse_lin/mse_tis);
}
