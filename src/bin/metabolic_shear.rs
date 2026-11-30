//! 代谢对称 incompatible optima + shear 流（Uppal & Vural 机制重建）：攻 ①c。
//!
//! 关键修正（之前模型的错）：通才每种产物速率**等于**专才（只是多付成本）→ 通才仍有平衡优势=峰。
//! Uppal&Vural 的 incompatible optima = 通才**每种产物都产得更少**（妥协活性位）：
//!   - 专才1(1,0)：P1 += u（满速）
//!   - 专才2(0,1)：P2 += u（满速）
//!   - 通才(1,1)：P1 += u/2 AND P2 += u/2（每种减半，妥协）
//! AND 门：本地 P1≥θ ∧ 本地 P2≥θ。公共品慢扩散 + **shear 流**（上半 +x、下半 -x，产物循环不流失）。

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

// shear 流：上半 +x、下半 -x（循环，不流失）
fn advect(field: &mut Vec<f64>, diff: f64, drift: f64) {
    let old = field.clone();
    let g = GRID as isize;
    for z in 0..GRID { for x in 0..GRID {
        let i = z * GRID + x;
        let (xi, zi) = (x as isize, z as isize);
        let mut sum = old[i];
        for (dx, dz) in [(-1isize,0),(1,0),(0,-1),(0,1)] {
            let nx = (((xi + dx) % g + g) % g) as usize;
            let nz = (((zi + dz) % g + g) % g) as usize;
            sum += old[nz * GRID + nx];
        }
        // shear：上半(z<32) 从上游(+x)流入，下半(z>=32) 从下游(-x)流入
        let dir = if z < GRID / 2 { 1isize } else { -1isize };
        let up = ((((xi - dir) % g + g) % g) as usize) * GRID + x;
        field[i] = old[i] * (1.0 - diff - drift) + (sum / 5.0) * diff + old[up] * drift;
    }}
}

#[derive(Clone, Copy)]
struct Cell { has_r1: bool, has_r2: bool, alive: bool }

#[derive(Clone, Copy)]
struct P { theta: f64, inject: f64, decay: f64, mu: f64, diff: f64, drift: f64, df: f64, sort: i32 }

struct World {
    r: Vec<f64>, p1: Vec<f64>, p2: Vec<f64>, cells: Vec<Cell>, rng: SplitMix64, p: P,
}

impl World {
    fn new(seed: u64, p: P) -> World {
        let mut w = World {
            r: vec![0.0; N], p1: vec![0.0; N], p2: vec![0.0; N],
            cells: vec![Cell { has_r1: true, has_r2: true, alive: false }; N],
            rng: SplitMix64::new(seed), p,
        };
        for z in 0..GRID { for x in 0..GRID {
            if (x + z) % 2 == 0 {
                let i = z * GRID + x;
                w.cells[i].alive = true;
                w.p1[i] = p.theta;
                w.p2[i] = p.theta;
            }
        }}
        w
    }

    fn tick(&mut self) {
        let mut rng = self.rng;
        for i in 0..N { self.r[i] += self.p.inject; }
        // 代谢：产公共品入本地场（incompatible optima：通才每种减半）
        for i in 0..N {
            if !self.cells[i].alive { continue; }
            let c = self.cells[i];
            if !c.has_r1 && !c.has_r2 { self.cells[i].alive = false; continue; }
            let u = self.r[i].min(2.0);
            self.r[i] -= u;
            match (c.has_r1, c.has_r2) {
                (true, true) => { self.p1[i] += u * 0.5; self.p2[i] += u * 0.5; }
                (true, false) => { self.p1[i] += u; }
                (false, true) => { self.p2[i] += u; }
                (false, false) => {}
            }
        }
        // shear 流 + 扩散
        advect(&mut self.p1, self.p.diff, self.p.drift);
        advect(&mut self.p2, self.p.diff, self.p.drift);

        // 复制：本地 P1≥θ ∧ P2≥θ
        for z in 0..GRID { for x in 0..GRID {
            let i = z * GRID + x;
            if !self.cells[i].alive { continue; }
            if self.p1[i] >= self.p.theta && self.p2[i] >= self.p.theta {
                let g = GRID as isize;
                let (xi, zi) = (x as isize, z as isize);
                let mut target = None;
                for (dx, dz) in [(-1isize,0),(1,0),(0,-1),(0,1)] {
                    let nx = (((xi + dx) % g + g) % g) as usize;
                    let nz = (((zi + dz) % g + g) % g) as usize;
                    let j = nz * GRID + nx;
                    if !self.cells[j].alive { target = Some(j); break; }
                }
                if let Some(j) = target {
                    self.p1[i] -= self.p.theta;
                    self.p2[i] -= self.p.theta;
                    let (mut r1, mut r2) = (self.cells[i].has_r1, self.cells[i].has_r2);
                    if rng.next() < self.p.mu {
                        if rng.next() < 0.5 { r1 = !r1; } else { r2 = !r2; }
                    }
                    self.cells[j] = Cell { has_r1: r1, has_r2: r2, alive: true };
                }
            }
        }}
        for i in 0..N {
            if self.cells[i].alive && rng.next() < self.p.decay { self.cells[i].alive = false; }
        }
        for i in 0..N { self.p1[i] *= 1.0 - self.p.df; self.p2[i] *= 1.0 - self.p.df; }

        // ②差异粘附 → 分选：相邻异型细胞按 Metropolis 交换（同型粘附更稳）
        for _ in 0..self.p.sort {
            let i = (rng.next() * N as f64) as usize;
            let (x, z) = (i % GRID, i / GRID);
            let g = GRID as isize;
            let (xi, zi) = (x as isize, z as isize);
            let dirs = [(-1isize,0isize),(1,0),(0,-1),(0,1)];
            let (dx, dz) = dirs[(rng.next() * 4.0) as usize];
            let j = (((zi + dz) % g + g) % g) as usize * GRID + (((xi + dx) % g + g) % g) as usize;
            if !self.cells[i].alive || !self.cells[j].alive { continue; }
            let same = |a: &Cell, b: &Cell| (a.has_r1 == b.has_r1 && a.has_r2 == b.has_r2) as i32;
            let before = {
                let mut s = 0;
                for (dx, dz) in [(-1isize,0),(1,0),(0,-1),(0,1)] {
                    let nx = (((xi + dx) % g + g) % g) as usize;
                    let nz = (((zi + dz) % g + g) % g) as usize;
                    let k = nz * GRID + nx;
                    if self.cells[k].alive { s += same(&self.cells[i], &self.cells[k]); }
                    let jx = ((((x as isize) + dx) % g + g) % g) as usize;
                    let jz = ((((z as isize + 1) + dz) % g + g) % g) as usize;
                    let k2 = jz * GRID + jx;
                    if self.cells[k2].alive { s += same(&self.cells[j], &self.cells[k2]); }
                }
                s
            };
            self.cells.swap(i, j);
            let after = {
                let mut s = 0;
                for (dx, dz) in [(-1isize,0),(1,0),(0,-1),(0,1)] {
                    let nx = (((xi + dx) % g + g) % g) as usize;
                    let nz = (((zi + dz) % g + g) % g) as usize;
                    let k = nz * GRID + nx;
                    if self.cells[k].alive { s += same(&self.cells[i], &self.cells[k]); }
                    let jx = ((((x as isize) + dx) % g + g) % g) as usize;
                    let jz = ((((z as isize + 1) + dz) % g + g) % g) as usize;
                    let k2 = jz * GRID + jx;
                    if self.cells[k2].alive { s += same(&self.cells[j], &self.cells[k2]); }
                }
                s
            };
            if after < before { self.cells.swap(i, j); } // 下坡才接受（同型粘附最大化）
        }
        self.rng = rng;
    }

    fn same_frac(&self) -> f64 {
        let g = GRID as isize;
        let (mut same, mut tot) = (0usize, 0usize);
        for z in 0..GRID { for x in 0..GRID {
            let i = z * GRID + x;
            if !self.cells[i].alive { continue; }
            let (xi, zi) = (x as isize, z as isize);
            for (dx, dz) in [(-1isize,0),(1,0),(0,-1),(0,1)] {
                let nx = (((xi + dx) % g + g) % g) as usize;
                let nz = (((zi + dz) % g + g) % g) as usize;
                let j = nz * GRID + nx;
                if self.cells[j].alive {
                    tot += 1;
                    if self.cells[i].has_r1 == self.cells[j].has_r1 && self.cells[i].has_r2 == self.cells[j].has_r2 { same += 1; }
                }
            }
        }}
        if tot == 0 { 0.0 } else { same as f64 / tot as f64 }
    }

    fn type_counts(&self) -> (usize, usize, usize, usize) {
        let (mut g, mut a, mut b, mut d) = (0, 0, 0, 0);
        for c in &self.cells { if c.alive {
            match (c.has_r1, c.has_r2) {
                (true, true) => g += 1, (true, false) => a += 1,
                (false, true) => b += 1, (false, false) => d += 1,
            }
        }}
        (g, a, b, d)
    }
}

fn main() {
    let get = |k: &str, d: f64| -> f64 {
        args().position(|a| a == k).and_then(|i| args().nth(i + 1)).and_then(|s| s.parse().ok()).unwrap_or(d)
    };
    let seeds = get("--seeds", 10.0) as u64;
    let ticks = get("--ticks", 30000.0) as u64;
    let p = P {
        theta: get("--theta", 8.0), inject: get("--inject", 1.0),
        decay: get("--decay", 0.05), mu: get("--mu", 0.005),
        diff: get("--diff", 0.05), drift: get("--drift", 0.2), df: get("--df", 0.01), sort: get("--sort", 0.0) as i32,
    };
    println!("shear incompatible-optima theta={} inject={} decay={} mu={} diff={} drift={} seeds={} ticks={}",
        p.theta, p.inject, p.decay, p.mu, p.diff, p.drift, seeds, ticks);

    let mut coexist = 0;
    for s in 0..seeds {
        let mut w = World::new(s, p);
        for _ in 0..ticks { w.tick(); }
        let (g, a, b, d) = w.type_counts();
        let tot = w.cells.iter().filter(|c| c.alive).count() as f64;
        let is_coexist = (a as f64 / tot) >= 0.1 && (b as f64 / tot) >= 0.1;
        if is_coexist { coexist += 1; }
        println!("  seed {s}: 通才={} P1专={} P2专={} 双删={} 共存={} 同型邻居={:.3}", g, a, b, d, if is_coexist { "✓" } else { "✗" }, w.same_frac());
    }
    println!("双专才共存 {coexist}/{seeds}");
}
