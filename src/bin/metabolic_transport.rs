//! 代谢输运模型（Uppal & Vural 2020 机制）：攻 ①c 稳定共存。
//!
//! 关键变化：公共品 P1/P2 从「8邻域即时池(充分混合)」改成**慢扩散场**（空间异质）。
//! codex 裁决：AND门=通才峰 只是充分混合/平均场的制品；加真实输运物理后 AND 门稳定出双专才共存。
//! - 字段 R/P1/P2/W 都慢扩散（扩散系数 d）。
//! - r1: 吃 R → 产 P1(入本地场) + W(入本地场)。r2: 吃 W(本地场) → 产 P2(入本地场)。
//! - 复制：本地 P1≥θ ∧ 本地 P2≥θ → 复制(消费本地 P1/P2)。
//! - 无 cell reserve、无池——复制靠本地场浓度，慢扩散 → 空间梯度 → 专才各占富集区共存。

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

fn diffuse(field: &mut Vec<f64>, diff: f64, drift: f64) {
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
        // advection：+x 方向漂移（上游格贡献流入）
        let up = ((((xi - 1) % g + g) % g) as usize) * GRID + x;
        field[i] = old[i] * (1.0 - diff - drift) + (sum / 5.0) * diff + old[up] * drift;
    }}
}

#[derive(Clone, Copy)]
struct Cell { has_r1: bool, has_r2: bool, alive: bool }

#[derive(Clone, Copy)]
struct P { c: f64, theta: f64, inject: f64, decay: f64, mu: f64, diff: f64, drift: f64, decay_field: f64 }

struct World {
    r: Vec<f64>, p1: Vec<f64>, p2: Vec<f64>, w: Vec<f64>, cells: Vec<Cell>,
    rng: SplitMix64, p: P,
}

impl World {
    fn new(seed: u64, p: P) -> World {
        let mut w = World {
            r: vec![0.0; N], p1: vec![0.0; N], p2: vec![0.0; N], w: vec![0.0; N],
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

        // 代谢：产公共品入本地场
        for i in 0..N {
            if !self.cells[i].alive { continue; }
            let c = self.cells[i];
            if !c.has_r1 && !c.has_r2 { self.cells[i].alive = false; continue; }
            if c.has_r1 {
                let u = self.r[i].min(2.0);
                self.r[i] -= u;
                self.p1[i] += (u - self.p.c).max(0.0);
                self.w[i] += u;
            }
            if c.has_r2 && !c.has_r1 {
                let v = self.w[i].min(2.0);
                self.w[i] -= v;
                self.p2[i] += (v - self.p.c).max(0.0);
            } else if c.has_r2 && c.has_r1 {
                // 通才：用自己的 W 产 P2
                self.p2[i] += (1.0 - self.p.c).max(0.0);
            }
        }

        // 慢扩散
        diffuse(&mut self.p1, self.p.diff, self.p.drift);
        diffuse(&mut self.p2, self.p.diff, self.p.drift);
        diffuse(&mut self.w, self.p.diff, self.p.drift);

        // 复制：本地 P1≥θ ∧ 本地 P2≥θ
        for z in 0..GRID { for x in 0..GRID {
            let i = z * GRID + x;
            if !self.cells[i].alive { continue; }
            if self.p1[i] >= self.p.theta && self.p2[i] >= self.p.theta {
                // 找空邻居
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

        // 死亡
        for i in 0..N {
            if self.cells[i].alive && rng.next() < self.p.decay {
                self.cells[i].alive = false;
            }
        }
        // 场衰减
        for i in 0..N {
            self.p1[i] *= 1.0 - self.p.decay_field;
            self.p2[i] *= 1.0 - self.p.decay_field;
            self.w[i] *= 1.0 - self.p.decay_field;
        }
        self.rng = rng;
    }

    fn type_counts(&self) -> (usize, usize, usize, usize) {
        let (mut g, mut a, mut b, mut d) = (0, 0, 0, 0);
        for c in &self.cells { if c.alive {
            match (c.has_r1, c.has_r2) {
                (true, true) => g += 1,
                (true, false) => a += 1,
                (false, true) => b += 1,
                (false, false) => d += 1,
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
        c: get("--c", 0.3), theta: get("--theta", 8.0), inject: get("--inject", 1.0),
        decay: get("--decay", 0.05), mu: get("--mu", 0.005),
        diff: get("--diff", 0.05), drift: get("--drift", 0.0), decay_field: get("--decay-field", 0.01),
    };
    println!("transport c={} theta={} inject={} decay={} mu={} diff={} seeds={} ticks={}",
        p.c, p.theta, p.inject, p.decay, p.mu, p.diff, seeds, ticks);

    let mut coexist = 0;
    for s in 0..seeds {
        let mut w = World::new(s, p);
        for _ in 0..ticks { w.tick(); }
        let (g, a, b, d) = w.type_counts();
        let tot = w.cells.iter().filter(|c| c.alive).count() as f64;
        // 共存判据：两专才谱系都持久（>0 且 ≥ 各 10%）
        let is_coexist = (a as f64 / tot) >= 0.1 && (b as f64 / tot) >= 0.1;
        if is_coexist { coexist += 1; }
        println!("  seed {s}: 通才={} P1专={} P2专={} 双删={} 共存={}", g, a, b, d, if is_coexist { "✓" } else { "✗" });
    }
    println!("双专才共存 {coexist}/{seeds}");
}
